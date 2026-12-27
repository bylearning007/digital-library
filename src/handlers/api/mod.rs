pub mod books;
pub mod auth;
pub mod donation;
pub mod member;

use axum::Router;
use crate::state::AppState;

pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/health", axum::routing::get(|axum::extract::State(state): axum::extract::State<AppState>| async move {
            axum::Json(serde_json::json!({ "success": true, "status": "ok", "app": state.config.app_name }))
        }))
        // Public API
        .route("/books", axum::routing::get(books::list))
        .route("/books/:id", axum::routing::get(books::detail))
        .route("/search", axum::routing::get(books::search))
        .route("/categories", axum::routing::get(books::categories))
        .route("/books/:id/read", axum::routing::get(books::read_url))
        .route("/donasi", axum::routing::get(donation::info))
        .route("/donasi/process", axum::routing::post(donation::process))

        // Auth API (for mobile app login/register)
        .route("/auth/register", axum::routing::post(auth::register))
        .route("/auth/login", axum::routing::post(auth::login))

        // Member API (requires auth token via Authorization: Bearer session_<id> or ?token=)
        .route("/member/profile", axum::routing::get(member::profile))
        .route("/member/loans", axum::routing::get(member::loans))
        .route("/member/favorites", axum::routing::get(member::favorites))
        .route("/member/favorites/:book_id", axum::routing::post(member::toggle_favorite))
        .route("/member/reading-progress/:book_id", axum::routing::post(member::update_progress))
        .route("/member/reading-progress/:book_id", axum::routing::get(member::get_progress))

        .with_state(state)
}
