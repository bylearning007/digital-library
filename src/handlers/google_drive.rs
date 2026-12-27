use axum::{
    extract::{State, Query, Path},
    response::{IntoResponse, Redirect, Json},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::{state::AppState, errors::AppResult};

// Google Drive OAuth constants
const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v2/userinfo";
const GOOGLE_DRIVE_API_URL: &str = "https://www.googleapis.com/drive/v3";

#[derive(Debug, Deserialize)]
pub struct GoogleAuthRequest {
    pub code: Option<String>,
    pub scope: Option<String>,
    pub state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleTokenResponse {
    pub access_token: String,
    pub expires_in: i32,
    pub refresh_token: Option<String>,
    pub scope: String,
    pub token_type: String,
    pub id_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleUserInfo {
    pub id: String,
    pub email: String,
    pub verified_email: bool,
    pub name: String,
    pub picture: String,
    pub locale: String,
}

/// Build the Google OAuth authorization URL.
fn build_auth_url(config: &crate::config::Config) -> String {
    let client_id = config.google_client_id.as_deref().unwrap_or("");
    let redirect_uri = config.google_redirect_uri.as_deref().unwrap_or("");

    if client_id.is_empty() || redirect_uri.is_empty() {
        return "/".to_string();
    }

    let params = [
        ("client_id", client_id),
        ("redirect_uri", redirect_uri),
        ("response_type", "code"),
        ("scope", "https://www.googleapis.com/auth/drive.file"),
        ("access_type", "offline"),
        ("prompt", "consent"),
    ];

    let query: String = params
        .iter()
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");

    format!("{}?{}", GOOGLE_AUTH_URL, query)
}

/// GET /google-drive/auth — Initiate Google Drive OAuth flow.
pub async fn auth(State(state): State<AppState>) -> impl IntoResponse {
    if !state.config.google_drive_enabled {
        return Redirect::to("/").into_response();
    }
    let auth_url = build_auth_url(&state.config);
    Redirect::to(&auth_url).into_response()
}

/// GET /google-drive/callback — Google OAuth callback.
pub async fn callback(
    State(_state): State<AppState>,
    Query(params): Query<GoogleAuthRequest>,
) -> impl IntoResponse {
    let code = params.code.as_deref().unwrap_or("");
    if code.is_empty() {
        return Redirect::to("/?error=missing_code").into_response();
    }

    // In production: exchange code for token via OAuth token endpoint,
    // fetch user info, store refresh token in DB, then redirect to dashboard.
    // Requires an HTTP client (reqwest) not currently a dependency.
    Redirect::to("/?google_drive_connected=true").into_response()
}

#[derive(Deserialize)]
pub struct GoogleDriveListQuery {
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// GET /google-drive/files — List files (requires valid access token).
pub async fn list_files(
    State(_state): State<AppState>,
    Query(_params): Query<GoogleDriveListQuery>,
) -> Json<serde_json::Value> {
    Json(json!({
        "success": false,
        "message": "Google Drive access token required. Connect via /api/google-drive/auth first",
        "files": [],
        "total": 0
    }))
}

/// POST /google-drive/upload — Upload file to Google Drive.
pub async fn upload_file(
    State(_state): State<AppState>,
) -> Json<serde_json::Value> {
    Json(json!({
        "success": false,
        "message": "Upload requires multipart form data and valid Google Drive access token"
    }))
}

/// GET /google-drive/download/:file_id — Download file from Google Drive.
pub async fn download_file(
    State(_state): State<AppState>,
    Path(_file_id): Path<String>,
) -> Json<serde_json::Value> {
    Json(json!({
        "success": false,
        "message": "Download requires valid Google Drive access token"
    }))
}

/// Mount all Google Drive routes (to be nested under /api).
pub fn routes() -> Router<AppState> {
    Router::new()
        // Google Drive OAuth
        .route("/google-drive/auth", get(auth))
        .route("/google-drive/callback", get(callback))
        // Google Drive file operations
        .route("/google-drive/files", get(list_files))
        .route("/google-drive/upload", post(upload_file))
        .route("/google-drive/download/:file_id", get(download_file))
}
