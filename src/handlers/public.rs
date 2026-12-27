use axum::{
    extract::{State, Path, Query},
    response::{Html, Redirect, IntoResponse},
    Form,
};
use serde::Deserialize;
use crate::{state::AppState, errors::AppResult};
use crate::models::{book::Book, category::Category, donation::Donation};
use crate::utils::html::escape_html;
use tracing::info;

#[derive(Deserialize)]
pub struct CatalogQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// Base HTML page
fn base_page(title: &str, app_name: &str, content: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="id"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>{} - {}</title>
<link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
<link href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css" rel="stylesheet">
<link href="/static/css/output.css" rel="stylesheet">
</head><body class="bg-gray-50 text-gray-900 antialiased">
<nav class="bg-white shadow-sm border-b border-gray-200 sticky top-0 z-50">
<div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
<div class="flex justify-between h-16 items-center">
<div class="flex items-center gap-2"><div class="bg-blue-600 p-2 rounded-lg"><i class="fas fa-book-open text-white text-xl"></i></div><span class="font-bold text-xl text-gray-900">{}</span></div>
<div class="hidden md:flex items-center space-x-8">
<a href="/" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Beranda</a>
<a href="/catalog" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Katalog</a>
</div>
<div class="flex items-center gap-3">
<a href="/catalog" class="hidden sm:flex items-center gap-2 px-4 py-2 bg-blue-600 text-white rounded-lg text-sm font-medium"><i class="fas fa-search"></i> Cari Buku</a>
<div class="hidden sm:flex items-center gap-2"><a href="/login" class="text-sm text-gray-600 hover:text-blue-600">Masuk</a><span class="text-gray-300">/</span><a href="/register" class="text-sm text-blue-600 hover:text-blue-700 font-medium">Daftar Gratis</a></div>
<div class="md:hidden"><button class="text-gray-600 hover:text-blue-600" onclick="document.getElementById('mobile-menu').classList.toggle('hidden')"><i class="fas fa-bars text-xl"></i></button></div>
</div></div></div></nav>
<div id="mobile-menu" class="hidden md:hidden bg-white border-t border-gray-200"><div class="px-4 py-4 space-y-4"><a href="/" class="block px-4 py-2 text-gray-600 hover:bg-gray-50 hover:text-blue-600 rounded">Beranda</a><a href="/catalog" class="block px-4 py-2 text-gray-600 hover:bg-gray-50 hover:text-blue-600 rounded">Katalog Buku</a><a href="/donasi" class="block px-4 py-2 text-gray-600 hover:bg-gray-50 hover:text-blue-600 rounded">Donasi</a><a href="/login" class="block px-4 py-2 text-gray-600 hover:bg-gray-50 hover:text-blue-600 rounded">Masuk</a><a href="/register" class="block px-4 py-2 text-blue-600 hover:bg-blue-50 font-medium rounded">Daftar Gratis</a></div></div>
<main>{}</main>
<footer class="bg-gray-900 text-gray-300 mt-auto"><div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-12"><div class="border-t border-gray-800 pt-8 text-center text-xs">&copy; 2026 {}. Dibangun dengan Rust, Axum, dan Tailwind CSS.</div></div></footer>
<script src="https://cdn.jsdelivr.net/npm/alpinejs@3.x.x/dist/cdn.min.js"></script>
</body></html>"#,
        title, app_name, app_name, content, app_name
    )
}

/// GET / - Landing page
pub async fn landing(State(state): State<AppState>) -> AppResult<Html<String>> {
    let _count: i64 = 0;
    let _cat_count: i64 = 0;
    Ok(Html(base_page("Beranda", &state.config.app_name, "Selamat datang di Perpustakaran Digital Nusantara")))
}

/// GET /catalog
pub async fn catalog(
    State(state): State<AppState>,
    Query(query): Query<CatalogQuery>,
) -> AppResult<Html<String>> {
    Ok(Html(base_page("Katalog Buku", &state.config.app_name, "Katalog buku akan ditampilkan di sini")))
}

/// GET /search
pub async fn search(
    State(_state): State<AppState>,
    Query(query): Query<CatalogQuery>,
) -> AppResult<impl IntoResponse> {
    Ok(Redirect::temporary("/catalog").into_response())
}

/// GET /books/:id
pub async fn book_detail(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Html<String>> {
    Ok(Html(base_page("Detail Buku", &state.config.app_name, "Detail buku akan ditampilkan di sini")))
}

/// GET /books/:id/read
pub async fn read_book(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Html<String>> {
    Ok(Html(base_page("Membaca", &state.config.app_name, "Pembaca buku akan ditampilkan di sini")))
}

/// GET /categories/:slug
pub async fn category_books(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> AppResult<Html<String>> {
    Ok(Html(base_page("Kategori", &state.config.app_name, "Buku kategori akan ditampilkan di sini")))
}

/// GET /about
pub async fn about(State(state): State<AppState>) -> AppResult<Html<String>> {
    Ok(Html(base_page("Tentang Kami", &state.config.app_name, "Informasi tentang perpustakaran digital")))
}

/// GET /contact
pub async fn contact(State(state): State<AppState>) -> AppResult<Html<String>> {
    Ok(Html(base_page("Kontak", &state.config.app_name, "Informasi kontak perpustakaran")))
}

/// GET /donasi
pub async fn donation_page(State(state): State<AppState>) -> AppResult<Html<String>> {
    let _total: i64 = 0;
    Ok(Html(base_page("Donasi", &state.config.app_name, "Halaman donasi akan ditampilkan di sini")))
}

/// POST /donasi/process
pub async fn process_donation(
    State(state): State<AppState>,
    Form(input): Form<crate::models::donation::NewDonationInput>,
) -> AppResult<impl IntoResponse> {
    Ok(Redirect::to("/donasi").into_response())
}
