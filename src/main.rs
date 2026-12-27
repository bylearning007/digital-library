mod config;
mod db;
mod state;
mod errors;
mod filters;
mod models;
mod handlers;
mod middleware;
mod services;
mod utils;

use axum::{
    Router,
    routing::{get, post},
    extract::State,
    response::Json,
};
use tower::ServiceBuilder;
use tower_http::{
    trace::TraceLayer,
    cors::CorsLayer,
    timeout::TimeoutLayer,
    services::ServeDir,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use std::net::SocketAddr;
use crate::{config::Config, db::{connect, run_migrations}, state::AppState};
use tower_http::compression::CompressionLayer;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env().expect("❌ Gagal memuat konfigurasi");
    tracing::info!("🚀 Memulai {}...", config.app_name);

    let pool = connect(&config).await.expect("❌ Gagal konek ke database");
    run_migrations(&pool).await.expect("❌ Gagal menjalankan migrasi");

    let state = AppState::new(pool, config.clone());

    // Build API routes
    let api_routes = handlers::api::routes(state.clone())
        .merge(handlers::google_drive::routes());

    // Web routes (server-rendered)
    let web_routes = Router::new()
        .route("/health", get(health))
        // Public routes
        .route("/", get(handlers::public::landing))
        .route("/catalog", get(handlers::public::catalog))
        .route("/search", get(handlers::public::search))
        .route("/books/:id", get(handlers::public::book_detail))
        .route("/books/:id/read", get(handlers::public::read_book))
        .route("/categories/:slug", get(handlers::public::category_books))
        .route("/about", get(handlers::public::about))
        .route("/contact", get(handlers::public::contact))
        .route("/donasi", get(handlers::public::donation_page))
        .route("/donasi/process", post(handlers::public::process_donation))

        // Auth routes (optional membership)
        .route("/login", get(handlers::auth::login_form).post(handlers::auth::login))
        .route("/register", get(handlers::auth::register_form).post(handlers::auth::register))
        .route("/logout", post(handlers::auth::logout))

        // Member routes (requires auth)
        .route("/member/dashboard", get(handlers::member::dashboard))
        .route("/member/profile", get(handlers::member::profile))
        .route("/member/loans", get(handlers::member::loans))
        .route("/member/favorites", get(handlers::member::favorites))
        .route("/books/:id/favorite", post(handlers::member::toggle_favorite))
        .route("/books/:id/loan", post(handlers::member::request_loan))

        // Librarian routes
        .route("/librarian/loans", get(handlers::librarian::loans))
        .route("/librarian/returns", get(handlers::librarian::returns))
        .route("/librarian/loans/:id/return", post(handlers::librarian::process_return))

        // Admin routes
        .route("/admin/dashboard", get(handlers::admin::dashboard))
        .route("/admin/books", get(handlers::admin::books))
        .route("/admin/books/new", get(handlers::admin::new_book_form).post(handlers::admin::create_book))
        .route("/admin/books/:id/edit", get(handlers::admin::edit_book_form).post(handlers::admin::update_book))
        .route("/admin/books/:id/delete", post(handlers::admin::delete_book))
        .route("/admin/categories", get(handlers::admin::categories))
        .route("/admin/members", get(handlers::admin::members))
        .route("/admin/reports", get(handlers::admin::reports))
        .route("/admin/donations", get(handlers::admin::donations))
        .route("/admin/donations/:id/complete", post(handlers::admin::complete_donation))
        .route("/admin/donations/:id/cancel", post(handlers::admin::cancel_donation))

        // Static files
        .nest_service("/static", ServeDir::new("static"))
        .nest_service("/uploads", ServeDir::new("static/uploads"));

    // Combine: API under /api, web under root
    let app = Router::new()
        .merge(web_routes)
        .nest("/api", api_routes)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(TimeoutLayer::new(std::time::Duration::from_secs(30)))
                .layer(CorsLayer::permissive())
        )
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", config.app_host, config.app_port)
        .parse()
        .expect("APP_HOST/APP_PORT tidak valid");
    tracing::info!("🌐 Server berjalan di http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    let db_ok = sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&state.db)
        .await
        .is_ok();
    Json(serde_json::json!({
        "success": true,
        "status": if db_ok { "ok" } else { "db_error" },
        "app": state.config.app_name,
    }))
}
