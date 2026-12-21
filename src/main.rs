#[cfg(test)]
mod tests;

mod auth;
mod jwtutils;
mod media;
mod structures;
mod ui;

use axum::{
    Router,
    extract::State,
    http::HeaderMap,
    response::IntoResponse,
    routing::{get, post},
};
use std::{env, sync::Arc};
use structures::{AppConfig, AppState};
use tokio::sync::RwLock;

fn get_file_config() -> AppConfig {
    let work_dir: std::path::PathBuf = env::var("APP_WORK_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            let mut exe_dir =
                env::current_exe().expect("Failed to find the current executable path!");
            exe_dir.pop();
            exe_dir
        });

    let config_path = work_dir.join("settings.json");

    let config_data =
        std::fs::read_to_string(config_path).expect("Failed to read settings.json file!");
    serde_json::from_str(&config_data).expect("settings.json format is invalid!")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = get_file_config();

    let client_jwt_secret_str = env::var("CLIENT_JWT_SECRET")
        .expect("CLIENT_JWT_SECRET must be set")
        .trim()
        .to_string();
    if client_jwt_secret_str.is_empty() {
        return Err("CLIENT_JWT_SECRET can not be empty".into());
    }

    let shared_state = Arc::new(AppState {
        config: RwLock::new(config),
        client_jwt_enc: jsonwebtoken::EncodingKey::from_secret(client_jwt_secret_str.as_bytes()),
        client_jwt_dec: jsonwebtoken::DecodingKey::from_secret(client_jwt_secret_str.as_bytes()),
    });

    let app = Router::new()
        .route("/", get(ui::ui_render))
        .route("/static/js/ui.js", get(ui::ui_js))
        .route("/static/css/ui.css", get(ui::ui_css))
        .route("/process/{source}/{*path}", get(media::process_file))
        .route("/api/admin/setup", get(state_setup))
        .route("/api/login", post(auth::sign_in))
        .route("/api/logout", post(auth::sign_out))
        .route("/api/session", get(auth::session))
        .route("/api/list", post(media::list_files))

        .route("/favicon.ico", get(ui::get_favicon))
        .route("/favicon-16x16.png", get(ui::get_favicon_16))
        .route("/favicon-32x32.png", get(ui::get_favicon_32))
        .route("/apple-touch-icon.png", get(ui::get_apple_touch_icon))
        .route("/android-chrome-192x192.png", get(ui::get_android_192))
        .route("/android-chrome-512x512.png", get(ui::get_android_512))
        .route("/site.webmanifest", get(ui::get_manifest))

        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();

    Ok(())
}

async fn state_setup(
    State(state): State<Arc<AppState>>,
    request_headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(status) = auth::authenticated_account(&state, &request_headers).await {
        return status.into_response();
    }

    let new_config = get_file_config();
    let mut config = state.config.write().await;
    *config = new_config;

    "Done".into_response()
}
