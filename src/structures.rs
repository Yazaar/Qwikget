use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Deserialize)]
pub struct SourceConfig {
    pub file_types: Vec<String>,
    pub path: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AccountConfig {
    pub password: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub sources: HashMap<String, SourceConfig>,
    #[serde(default)]
    pub accounts: HashMap<String, AccountConfig>,
}

pub struct AppState {
    pub config: RwLock<AppConfig>,
    pub client_jwt_enc: jsonwebtoken::EncodingKey,
    pub client_jwt_dec: jsonwebtoken::DecodingKey,
}

#[derive(Deserialize)]
pub struct VideoOptions {
    pub res: Option<i32>,
    pub crf: Option<u8>,
    pub bitrate: Option<String>,
    pub start: Option<String>,
    pub duration: Option<String>,
    pub download: Option<bool>,
    pub transcode: Option<bool>,
    pub compatibility_stream: Option<bool>,
    pub crop_x: Option<i32>,
    pub crop_y: Option<i32>,
    pub crop_width: Option<i32>,
    pub crop_height: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct ListRequest {
    pub source: String,
    pub path: String,
}

#[derive(Debug, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub entry_type: String,
}

#[derive(Debug, Serialize)]
pub struct ListResponse {
    pub items: Vec<FileEntry>,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub(crate) error: ErrorDetails,
}

#[derive(Serialize)]
pub struct ErrorDetails {
    pub message: String,
}
