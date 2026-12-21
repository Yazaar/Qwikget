use crate::{
    auth::{AuthenticatedAccount, source_is_accessible},
    jwtutils::{create_token, validate_token},
    media::{media_content_type, parse_byte_range},
    structures::{FileEntry, SourceConfig},
};
use chrono::Utc;
use jsonwebtoken::{DecodingKey, EncodingKey};
use std::path::Path;

#[test]
fn creates_a_token_valid_for_one_hour() {
    let secret = b"unit-test-secret";
    let started_at = Utc::now().timestamp();
    let token = create_token("usrname", &EncodingKey::from_secret(secret)).unwrap();
    let claims = validate_token(&token, DecodingKey::from_secret(secret)).unwrap();
    let expires_at = jsonwebtoken::dangerous::insecure_decode::<serde_json::Value>(&token)
        .unwrap()
        .claims["exp"]
        .as_i64()
        .unwrap();
    let ended_at = Utc::now().timestamp();

    assert_eq!(claims.sub, "usrname");
    assert!(expires_at >= started_at + 3600);
    assert!(expires_at <= ended_at + 3600);
}

#[test]
fn parses_full_open_ended_and_suffix_ranges() {
    assert_eq!(parse_byte_range("bytes=2-5", 10), Ok(Some((2, 5))));
    assert_eq!(parse_byte_range("bytes=7-", 10), Ok(Some((7, 9))));
    assert_eq!(parse_byte_range("bytes=-3", 10), Ok(Some((7, 9))));
}

#[test]
fn rejects_unsatisfiable_and_multiple_ranges() {
    assert_eq!(parse_byte_range("bytes=10-", 10), Err(()));
    assert_eq!(parse_byte_range("bytes=5-3", 10), Err(()));
    assert_eq!(parse_byte_range("bytes=0-1,4-5", 10), Err(()));
}

#[test]
fn returns_image_content_types_case_insensitively() {
    assert_eq!(media_content_type(Path::new("photo.JPG")), "image/jpeg");
    assert_eq!(media_content_type(Path::new("photo.png")), "image/png");
    assert_eq!(media_content_type(Path::new("photo.webp")), "image/webp");
}

#[test]
fn serializes_file_entry_with_its_field_name() {
    let entry = FileEntry {
        name: "video.mp4".to_string(),
        entry_type: "file".to_string(),
    };

    assert_eq!(
        serde_json::to_value(entry).unwrap(),
        serde_json::json!({"name": "video.mp4", "entry_type": "file"})
    );
}

#[test]
fn source_permissions_require_a_matching_account_permission() {
    let account = AuthenticatedAccount {
        username: "alice".to_string(),
        permissions: vec!["abc123".to_string()],
    };
    let restricted_source = SourceConfig {
        path: String::new(),
        file_types: Vec::new(),
        permissions: vec!["abc123".to_string()],
    };
    let inaccessible_source = SourceConfig {
        permissions: vec!["other".to_string()],
        ..restricted_source.clone()
    };
    let unrestricted_source = SourceConfig {
        permissions: Vec::new(),
        ..restricted_source.clone()
    };

    assert!(source_is_accessible(&restricted_source, &account));
    assert!(!source_is_accessible(&inaccessible_source, &account));
    assert!(source_is_accessible(&unrestricted_source, &account));
}
