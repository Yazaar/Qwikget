use crate::{
    auth::{self, AuthenticatedAccount},
    structures::*,
};
use axum::{
    Json,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use std::{path::PathBuf, process::Stdio, sync::Arc};
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio_stream::StreamExt;
use tokio_util::io::ReaderStream;

async fn find_resource(
    state: &Arc<AppState>,
    source: &str,
    file_path: &str,
    account: &AuthenticatedAccount,
) -> Result<(PathBuf, SourceConfig), (StatusCode, &'static str)> {
    let source_config = {
        let config = state.config.read().await;

        config
            .sources
            .get(source)
            .cloned()
            .ok_or((StatusCode::NOT_FOUND, "Source does not exist"))?
    };

    if !auth::source_is_accessible(&source_config, account) {
        return Err((StatusCode::FORBIDDEN, "Access denied"));
    }

    let base_dir = std::path::Path::new(&source_config.path);
    let target_path = base_dir.join(file_path.trim_start_matches('/'));
    let canonical_base = base_dir.canonicalize().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Configured source folder does not exist",
        )
    })?;
    let canonical_target = target_path.canonicalize().map_err(|_| {
        (
            StatusCode::NOT_FOUND,
            "Requested file not found or path invalid",
        )
    })?;

    if !canonical_target.starts_with(&canonical_base) {
        return Err((StatusCode::FORBIDDEN, "Access Denied: Path out of bounds"));
    }

    Ok((canonical_target, source_config))
}

pub(crate) async fn list_files(
    State(state): State<Arc<AppState>>,
    request_headers: HeaderMap,
    Json(payload): Json<ListRequest>,
) -> impl IntoResponse {
    let account = match auth::authenticated_account(&state, &request_headers).await {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };

    if payload.source.is_empty() {
        let config = state.config.read().await;
        let mut sources: Vec<_> = config
            .sources
            .iter()
            .filter(|(_, source)| auth::source_is_accessible(source, &account))
            .map(|(name, _)| name.clone())
            .collect();
        sources.sort();

        return (
            StatusCode::OK,
            Json(ListResponse {
                items: sources
                    .into_iter()
                    .map(|name| FileEntry {
                        name,
                        entry_type: "folder".to_string(),
                    })
                    .collect(),
            }),
        )
            .into_response();
    }

    let (requested_path, source_config) =
        match find_resource(&state, &payload.source, &payload.path, &account).await {
            Ok(resource) => resource,
            Err((status, message)) => {
                let body = ErrorResponse {
                    error: ErrorDetails {
                        message: message.into(),
                    },
                };

                return (status, Json(body)).into_response();
            }
        };

    let mut items = Vec::new();
    let entries = match tokio::fs::read_dir(&requested_path).await {
        Ok(entries) => entries,
        Err(_err) => {
            let body = ErrorResponse {
                error: ErrorDetails {
                    message: "Failed to read directory".to_string(),
                },
            };

            return (StatusCode::BAD_REQUEST, Json(body)).into_response();
        }
    };

    let mut entries = entries;
    while let Ok(Some(entry)) = entries.next_entry().await {
        let file_type = match entry.file_type().await {
            Ok(ft) if ft.is_dir() => "folder",
            Ok(_) => "file",
            Err(_) => "file",
        };

        let file_name = entry.file_name().to_string_lossy().to_string();

        let allowed = file_type == "folder"
            || source_config
                .file_types
                .iter()
                .any(|ext| ext == "*" || file_name.ends_with(ext));

        if allowed {
            items.push(FileEntry {
                name: file_name,
                entry_type: file_type.to_string(),
            });
        }
    }

    (StatusCode::OK, Json(ListResponse { items })).into_response()
}

pub(crate) async fn process_file(
    State(state): State<Arc<AppState>>,
    Path((source, file_path)): Path<(String, String)>,
    Query(options): Query<VideoOptions>,
    request_headers: HeaderMap,
) -> impl IntoResponse {
    let account = match auth::authenticated_account(&state, &request_headers).await {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };

    let (requested_path, _) = match find_resource(&state, &source, &file_path, &account).await {
        Ok(resource) => resource,
        Err((status, message)) => {
            return (status, message).into_response();
        }
    };

    let download = options.download.unwrap_or(false);
    let transcode = options.transcode.unwrap_or(false);
    if !transcode {
        return serve_original_file(requested_path, download, &request_headers).await;
    }

    let crop = match (
        options.crop_x,
        options.crop_y,
        options.crop_width,
        options.crop_height,
    ) {
        (None, None, None, None) => None,
        (Some(x), Some(y), Some(width), Some(height))
            if x >= 0 && y >= 0 && width > 0 && height > 0 =>
        {
            Some((x, y, width, height))
        }
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                "Crop requires non-negative x/y and positive width/height",
            )
                .into_response();
        }
    };

    let file_stem = std::path::Path::new(&requested_path)
        .file_stem()
        .expect("No file name found in path")
        .to_string_lossy();

    let filename = format!("{file_stem}.mp4");

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "video/mp4".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        content_disposition("attachment", &filename),
    );

    let ffmpeg_path = std::env::var_os("FFMPEG_PATH").unwrap_or_else(|| "ffmpeg".into());
    let mut command = tokio::process::Command::new(ffmpeg_path);

    match &options.start {
        Some(start_time) => {
            command.arg("-ss").arg(start_time);
        }
        None => {}
    }

    command.arg("-i").arg(requested_path);

    match &options.duration {
        Some(total_dur) => {
            command.arg("-t").arg(total_dur);
        }
        None => {}
    }

    command.arg("-c:v").arg("libx264");

    let compatibility_stream = options.compatibility_stream.unwrap_or(false);
    if compatibility_stream {
        command.arg("-pix_fmt").arg("yuv420p");
    }

    if let Some(bitrate) = &options.bitrate {
        command.arg("-b:v").arg(bitrate);
    } else if let Some(crf_val) = options.crf {
        command.arg("-crf").arg(crf_val.to_string());
    }

    let mut filters = Vec::new();
    if let Some((x, y, width, height)) = crop {
        filters.push(format!("crop={width}:{height}:{x}:{y}:exact=1"));
        if width % 2 != 0 || height % 2 != 0 {
            filters.push("pad=ceil(iw/2)*2:ceil(ih/2)*2".to_string());
        }
    }
    if let Some(resolution) = options.res {
        filters.push(format!("scale=-2:{resolution}"));
    }
    if !filters.is_empty() {
        command.arg("-vf").arg(filters.join(","));
    }

    command.arg("-c:a").arg("aac");

    if compatibility_stream {
        command.arg("-ac").arg("2");
    }

    command
        .arg("-f")
        .arg("mp4")
        .arg("-movflags")
        .arg("frag_keyframe+empty_moov");

    command
        .arg("pipe:1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = command.spawn().expect("Failed to start ffmpeg");

    let stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();

    tokio::spawn(async move {
        let mut buffer = Vec::new();
        let mut raw_buf = [0u8; 512];

        while let Ok(n) = stderr.read(&mut raw_buf).await {
            if n == 0 {
                break;
            }

            for &byte in &raw_buf[..n] {
                if byte == b'\r' || byte == b'\n' {
                    if let Ok(line) = std::str::from_utf8(&buffer) {
                        if line.contains("time=") {
                            if let Some(time_part) = line.split("time=").nth(1) {
                                if let Some(current_time) = time_part.split_whitespace().next() {
                                    println!("FFmpeg Transcoded Up To: {}", current_time);
                                }
                            }
                        }
                    }
                    buffer.clear();
                } else {
                    buffer.push(byte);
                }
            }
        }
    });

    let mut stream = ReaderStream::new(stdout);

    let base_stream = async_stream::stream! {
        use tokio::time::timeout;
        use std::time::Duration;

        loop {
            match timeout(Duration::from_secs(10), stream.next()).await {
                Ok(Some(item)) => {
                    yield item;
                }
                Ok(None) => {
                    break;
                }
                Err(_) => {
                    println!("Client idle timeout, killing ffmpeg");
                    break;
                }
            }
        }
    };

    struct KillOnDrop(tokio::process::Child);
    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            let _ = self.0.start_kill();
            println!("ffmpeg process terminated-");
        }
    }

    let child_guard = KillOnDrop(child);

    let managed_stream = async_stream::stream! {
        let mut _keep_alive = child_guard;

        for await chunk in base_stream {
            yield chunk;
        }

        let _ = _keep_alive.0.wait().await;
    };

    let body = Body::from_stream(managed_stream);
    (headers, body).into_response()
}

async fn serve_original_file(
    path: PathBuf,
    download: bool,
    request_headers: &HeaderMap,
) -> Response {
    let mut file = match tokio::fs::File::open(&path).await {
        Ok(file) => file,
        Err(_) => return (StatusCode::NOT_FOUND, "File not found").into_response(),
    };

    let metadata = match file.metadata().await {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => return (StatusCode::BAD_REQUEST, "Requested path is not a file").into_response(),
    };
    let size = metadata.len();

    let requested_range = request_headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok());
    let range = match requested_range {
        Some(value) => match parse_byte_range(value, size) {
            Ok(range) => range,
            Err(()) => {
                let mut headers = HeaderMap::new();
                headers.insert(
                    header::CONTENT_RANGE,
                    format!("bytes */{size}").parse().unwrap(),
                );
                return (StatusCode::RANGE_NOT_SATISFIABLE, headers, Body::empty()).into_response();
            }
        },
        None => None,
    };

    let (status, start, end) = match range {
        Some((start, end)) => (StatusCode::PARTIAL_CONTENT, start, end),
        None => (StatusCode::OK, 0, size.saturating_sub(1)),
    };
    let content_length = if size == 0 { 0 } else { end - start + 1 };

    if start > 0 && file.seek(SeekFrom::Start(start)).await.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to read file").into_response();
    }

    let filename = path.file_name().unwrap_or_default().to_string_lossy();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        media_content_type(&path).parse().unwrap(),
    );
    headers.insert(
        header::CONTENT_LENGTH,
        content_length.to_string().parse().unwrap(),
    );
    headers.insert(header::ACCEPT_RANGES, "bytes".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        content_disposition(if download { "attachment" } else { "inline" }, &filename),
    );
    if status == StatusCode::PARTIAL_CONTENT {
        headers.insert(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{size}").parse().unwrap(),
        );
    }

    let body = Body::from_stream(ReaderStream::new(file.take(content_length)));
    (status, headers, body).into_response()
}

pub(crate) fn parse_byte_range(value: &str, size: u64) -> Result<Option<(u64, u64)>, ()> {
    let Some(value) = value.strip_prefix("bytes=") else {
        return Ok(None);
    };
    if value.contains(',') {
        return Err(());
    }

    let (start, end) = value.split_once('-').ok_or(())?;
    if start.is_empty() {
        let suffix_length = end.parse::<u64>().map_err(|_| ())?;
        if suffix_length == 0 || size == 0 {
            return Err(());
        }
        return Ok(Some((size.saturating_sub(suffix_length), size - 1)));
    }

    let start = start.parse::<u64>().map_err(|_| ())?;
    if start >= size {
        return Err(());
    }
    let end = if end.is_empty() {
        size - 1
    } else {
        end.parse::<u64>().map_err(|_| ())?.min(size - 1)
    };
    if end < start {
        return Err(());
    }
    Ok(Some((start, end)))
}

pub(crate) fn media_content_type(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" | "qt" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "mpeg" | "mpg" => "video/mpeg",
        "wmv" => "video/x-ms-wmv",
        "flv" => "video/x-flv",
        "ts" => "video/mp2t",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "tif" | "tiff" => "image/tiff",
        _ => "application/octet-stream",
    }
}

fn content_disposition(disposition: &str, filename: &str) -> header::HeaderValue {
    let safe_filename: String = filename
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_' | ' ') {
                character
            } else {
                '_'
            }
        })
        .collect();
    format!("{disposition}; filename=\"{safe_filename}\"")
        .parse()
        .unwrap()
}
