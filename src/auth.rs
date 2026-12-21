use crate::{
    jwtutils,
    structures::{AppState, ErrorDetails, ErrorResponse, SourceConfig},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const AUTH_COOKIE: &str = "qwikget_auth";

#[derive(Deserialize)]
pub(crate) struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    token: String,
    username: String,
}

#[derive(Serialize)]
struct SessionResponse {
    username: String,
}

#[derive(Clone)]
pub(crate) struct AuthenticatedAccount {
    pub(crate) username: String,
    pub(crate) permissions: Vec<String>,
}

pub(crate) async fn sign_in(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> Response {
    let password_hash = {
        let config = state.config.read().await;
        config
            .accounts
            .get(&payload.username)
            .map(|account| account.password.clone())
    };

    let Some(password_hash) = password_hash else {
        return auth_error(StatusCode::UNAUTHORIZED, "Invalid username or password.");
    };

    let password_matches = match bcrypt::verify(&payload.password, &password_hash) {
        Ok(matches) => matches,
        Err(error) => {
            eprintln!("Invalid bcrypt password hash configured for account: {error}");
            return auth_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Account authentication is misconfigured.",
            );
        }
    };
    if !password_matches {
        return auth_error(StatusCode::UNAUTHORIZED, "Invalid username or password.");
    }

    let token = match jwtutils::create_token(&payload.username, &state.client_jwt_enc) {
        Ok(token) => token,
        Err(error) => {
            eprintln!("Failed to create authentication token: {error}");
            return auth_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not create an authentication token.",
            );
        }
    };

    let mut headers = HeaderMap::new();
    headers.insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    let cookie = format!("{AUTH_COOKIE}={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age=3600");
    headers.insert(
        header::SET_COOKIE,
        cookie
            .parse()
            .expect("JWT cookie must be a valid header value"),
    );

    (
        StatusCode::OK,
        headers,
        Json(LoginResponse {
            token,
            username: payload.username,
        }),
    )
        .into_response()
}

pub(crate) async fn sign_out() -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        format!("{AUTH_COOKIE}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0")
            .parse()
            .expect("Logout cookie must be a valid header value"),
    );
    (StatusCode::NO_CONTENT, headers).into_response()
}

pub(crate) async fn session(
    State(state): State<Arc<AppState>>,
    request_headers: HeaderMap,
) -> Response {
    match authenticated_account(&state, &request_headers).await {
        Ok(account) => Json(SessionResponse {
            username: account.username,
        })
        .into_response(),
        Err(status) => status.into_response(),
    }
}

fn auth_error(status: StatusCode, message: &str) -> Response {
    (
        status,
        Json(ErrorResponse {
            error: ErrorDetails {
                message: message.to_string(),
            },
        }),
    )
        .into_response()
}

fn token_from_headers(headers: &HeaderMap) -> Option<&str> {
    if let Some(token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
    {
        return Some(token);
    }

    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|cookie| {
            let (name, value) = cookie.trim().split_once('=')?;
            (name == AUTH_COOKIE).then_some(value)
        })
}

pub(crate) async fn authenticated_account(
    state: &Arc<AppState>,
    request_headers: &HeaderMap,
) -> Result<AuthenticatedAccount, StatusCode> {
    let token = token_from_headers(request_headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let claims = jwtutils::validate_token(token, state.client_jwt_dec.clone())
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    let config = state.config.read().await;
    let account = config
        .accounts
        .get(&claims.sub)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(AuthenticatedAccount {
        username: claims.sub,
        permissions: account.permissions.clone(),
    })
}

pub(crate) fn source_is_accessible(source: &SourceConfig, account: &AuthenticatedAccount) -> bool {
    source.permissions.is_empty()
        || source
            .permissions
            .iter()
            .any(|required| account.permissions.contains(required))
}
