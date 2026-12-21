use axum::{response::Html, response::IntoResponse};

pub(crate) async fn ui_render() -> Html<&'static str> {
    Html(include_str!("../ui/index.html"))
}

pub(crate) async fn ui_js() -> impl IntoResponse {
    (
        [("Content-Type", "application/javascript")],
        include_str!("../ui/index.js"),
    )
}

pub(crate) async fn ui_css() -> impl IntoResponse {
    (
        [("Content-Type", "text/css")],
        include_str!("../ui/index.css"),
    )
}

pub(crate) async fn get_favicon() -> impl IntoResponse {
    (
        [
            ("Content-Type", "image/x-icon"),
            ("Cache-Control", "public, max-age=604800"),
        ],
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/favicon/favicon.ico")),
    )
}

pub(crate) async fn get_favicon_16() -> impl IntoResponse {
    (
        [("Content-Type", "image/png"), ("Cache-Control", "public, max-age=604800")],
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/favicon/favicon-16x16.png")),
    )
}

pub(crate) async fn get_favicon_32() -> impl IntoResponse {
    (
        [("Content-Type", "image/png"), ("Cache-Control", "public, max-age=604800")],
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/favicon/favicon-32x32.png")),
    )
}

pub(crate) async fn get_apple_touch_icon() -> impl IntoResponse {
    (
        [("Content-Type", "image/png"), ("Cache-Control", "public, max-age=604800")],
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/favicon/apple-touch-icon.png")),
    )
}

pub(crate) async fn get_android_192() -> impl IntoResponse {
    (
        [("Content-Type", "image/png"), ("Cache-Control", "public, max-age=604800")],
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/favicon/android-chrome-192x192.png")),
    )
}

pub(crate) async fn get_android_512() -> impl IntoResponse {
    (
        [("Content-Type", "image/png"), ("Cache-Control", "public, max-age=604800")],
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/favicon/android-chrome-512x512.png")),
    )
}

pub(crate) async fn get_manifest() -> impl IntoResponse {
    (
        [
            ("Content-Type", "application/manifest+json"),
            ("Cache-Control", "public, max-age=86400"),
        ],
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/favicon/site.webmanifest")),
    )
}
