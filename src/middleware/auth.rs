use axum::{
    extract::{State, Request},
    middleware::Next,
    response::Response,
};
use crate::state::AppState;

// Optional auth middleware - extracts user from session if present
pub async fn optional_auth(
    State(_state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    next.run(request).await
}
