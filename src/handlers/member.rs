use axum::{
    extract::{State, Path},
    http::HeaderMap,
    response::{Html, Redirect, Json, IntoResponse},
};
use serde::Serialize;
use crate::{state::AppState, errors::AppResult};
use crate::models::{
    loan::{Loan, NewLoanInput},
    reading_progress::ReadingProgress,
    favorite::Favorite,
    book::Book,
    user::User,
};

fn get_user_id_from_session(headers: &HeaderMap) -> Option<String> {
    let cookie = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
    for part in cookie.split(';') {
        let part = part.trim();
        if part.starts_with("session=user_id=") {
            let id_str = part.strip_prefix("session=user_id=")?;
            return Some(id_str.to_string());
        }
    }
    None
}

fn require_auth(headers: &HeaderMap) -> Result<String, Html<String>> {
    match get_user_id_from_session(headers) {
        Some(id) => Ok(id),
        None => Err(Html(
            "<script>window.location.href='/login';</script><p>Silakan login terlebih dahulu.</p>".to_string(),
        )),
    }
}

fn member_page(title: &str, app_name: &str, user_name: &str, content: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="id"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>{} - {}</title>
<link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
<link href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css" rel="stylesheet">
<link href="/static/css/output.css" rel="stylesheet">
</head><body class="bg-gray-50"><nav class="bg-white shadow-sm border-b border-gray-200 sticky top-0 z-50"><div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8"><div class="flex justify-between h-16 items-center"><div class="flex items-center gap-2"><div class="bg-blue-600 p-2 rounded-lg"><i class="fas fa-book-open text-white text-xl"></i></div><span class="font-bold text-xl text-gray-900">{}</span></div><div class="hidden md:flex items-center space-x-8"><a href="/" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Beranda</a><a href="/catalog" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Katalog</a><a href="/member/dashboard" class="text-blue-600 font-medium px-3 py-2 rounded-md">Dashboard</a><a href="/member/loans" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Peminjaman</a><a href="/member/favorites" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Favorit</a><a href="/logout" class="text-red-600 hover:text-red-700 font-medium px-3 py-2 rounded-md" onclick="if(!confirm('Keluar?')) return false;">Keluar</a></div><div class="flex items-center gap-3"><a href="/catalog" class="hidden sm:flex items-center gap-2 px-4 py-2 bg-blue-600 text-white rounded-lg text-sm font-medium"><i class="fas fa-search"></i> Cari Buku</a><div class="md:hidden"><button class="text-gray-600 hover:text-blue-600" onclick="document.getElementById('mobile-menu').classList.toggle('hidden')"><i class="fas fa-bars text-xl"></i></button></div></div></div></div></nav><div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8"><div class="flex justify-between items-center mb-8"><div><h1 class="text-2xl font-bold text-gray-900">{}</h1><p class="text-gray-600">Selamat datang kembali, {}</p></div><a href="/catalog" class="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700">Kunjungi Katalog</a></div>{}</div></body></html>"#,
        title, app_name, app_name, title, user_name, content
    )
}

// GET /member/dashboard
pub async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    let user_id = match require_auth(&headers) {
        Ok(id) => id,
        Err(html) => return Ok(html),
    };

    let user = User::find_by_id(&state.db, &user_id).await?
        .ok_or_else(|| crate::errors::AppError::NotFound("Pengguna tidak ditemukan".to_string()))?;

    let loans = Loan::list_by_user(&state.db, &user_id).await?;
    let favorites = Favorite::list_by_user(&state.db, &user_id).await?;
    let progress = ReadingProgress::list_by_user(&state.db, &user_id).await?;

    let content = format!(
        r#"<div class="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8"><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-100"><div class="text-xs text-gray-500 uppercase mb-1">Peminjaman Aktif</div><div class="text-2xl font-bold text-gray-900">{}</div></div><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-100"><div class="text-xs text-gray-500 uppercase mb-1">Favorit</div><div class="text-2xl font-bold text-gray-900">{}</div></div><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-100"><div class="text-xs text-gray-500 uppercase mb-1">Progres Baca</div><div class="text-2xl font-bold text-gray-900">{}</div></div></div><div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><div class="px-6 py-4 border-b border-gray-200"><h3 class="font-bold text-gray-900">Peminjaman Terkini</h3></div><div class="overflow-x-auto"><table class="w-full text-left"><thead class="bg-gray-50"><tr><th class="px-6 py-3 text-sm font-medium text-gray-600">Buku</th><th class="px-6 py-3 text-sm font-medium text-gray-600">Tanggal Pinjam</th><th class="px-6 py-3 text-sm font-medium text-gray-600">Jatuh Tempo</th><th class="px-6 py-3 text-sm font-medium text-gray-600">Status</th></tr></thead><tbody>{}</tbody></table></div></div>"#,
        loans.len(),
        favorites.len(),
        progress.len(),
        if loans.is_empty() {
            r#"<tr><td colspan="4" class="px-6 py-4 text-center text-gray-500">Belum ada peminjaman</td></tr>"#.to_string()
        } else {
            loans.into_iter().map(|l| {
                let status_class = if l.status == "overdue" { "bg-red-100 text-red-700" } else { "bg-blue-100 text-blue-700" };
                format!(
                    r#"<tr class="border-b border-gray-100 hover:bg-gray-50"><td class="px-6 py-4 text-gray-900 font-medium">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4"><span class="px-2 py-1 {} text-xs font-medium rounded">{}</span></td></tr>"#,
                    l.book_title.unwrap_or_default(),
                    l.loan_date,
                    l.due_date,
                    status_class,
                    l.status
                )
            }).collect::<Vec<_>>().join("")
        }
    );

    Ok(Html(member_page("Dashboard Anggota", &state.config.app_name, &user.full_name, &content)))
}

// GET /member/profile
pub async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    let user_id = match require_auth(&headers) {
        Ok(id) => id,
        Err(html) => return Ok(html),
    };

    let user = User::find_by_id(&state.db, &user_id).await?
        .ok_or_else(|| crate::errors::AppError::NotFound("Pengguna tidak ditemukan".to_string()))?;

    let content = format!(
        r#"<div class="max-w-lg mx-auto"><div class="bg-white p-8 rounded-xl shadow-sm border border-gray-200"><div class="text-center mb-8"><div class="bg-blue-100 text-blue-600 p-4 rounded-full inline-block mb-4"><i class="fas fa-user text-2xl"></i></div><h2 class="text-2xl font-bold text-gray-900">{}</h2><p class="text-gray-600">{}</p></div><div class="space-y-6"><div class="border-b border-gray-100 pb-4"><label class="block text-sm font-medium text-gray-700 mb-1">Email</label><p class="text-gray-600">{}</p></div><div class="border-b border-gray-100 pb-4"><label class="block text-sm font-medium text-gray-700 mb-1">Nama Lengkap</label><p class="text-gray-600">{}</p></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Role</label><p class="text-gray-600">{}</p></div></div><div class="mt-8 flex gap-3"><a href="/member/loans" class="flex-1 py-3 bg-gray-100 text-gray-700 rounded-lg text-center hover:bg-gray-200">Peminjaman Saya</a><a href="/catalog" class="flex-1 py-3 bg-blue-600 text-white rounded-lg text-center hover:bg-blue-700">Baca Buku</a></div></div></div>"#,
        user.full_name, user.email, user.email, user.full_name, user.role
    );

    Ok(Html(member_page("Profil Saya", &state.config.app_name, &user.full_name, &content)))
}

// GET /member/loans
pub async fn loans(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    let user_id = match require_auth(&headers) {
        Ok(id) => id,
        Err(html) => return Ok(html),
    };

    let loans = Loan::list_by_user(&state.db, &user_id).await?;
    let loan_items: String = if loans.is_empty() {
        r#"<tr><td colspan="5" class="px-6 py-4 text-center text-gray-500">Belum ada riwayat peminjaman</td></tr>"#.to_string()
    } else {
        loans.into_iter().map(|l| {
            let status_class = if l.status == "overdue" { "bg-red-100 text-red-700" } else if l.status == "active" { "bg-blue-100 text-blue-700" } else { "bg-green-100 text-green-700" };
            format!(
                r#"<tr class="border-b border-gray-100 hover:bg-gray-50"><td class="px-6 py-4 text-gray-900 font-medium">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">Rp {}</td><td class="px-6 py-4"><span class="px-2 py-1 {} text-xs font-medium rounded">{}</span></td></tr>"#,
                l.book_title.unwrap_or_default(),
                l.loan_date,
                l.due_date,
                l.fine_amount,
                status_class,
                l.status
            )
        }).collect::<Vec<_>>().join("")
    };

    let content = format!(
        r#"<div class="flex justify-between items-center mb-8"><h1 class="text-2xl font-bold text-gray-900">Peminjaman Saya</h1><a href="/catalog" class="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 text-sm">Katalog</a></div><div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><div class="px-6 py-4 border-b border-gray-200"><h3 class="font-bold text-gray-900">Riwayat Peminjaman</h3></div><div class="overflow-x-auto"><table class="w-full text-left"><thead class="bg-gray-50"><tr><th class="px-6 py-3 text-sm font-medium text-gray-600">Buku</th><th class="px-6 py-3 text-sm font-medium text-gray-600">Tanggal Pinjam</th><th class="px-6 py-3 text-sm font-medium text-gray-600">Jatuh Tempo</th><th class="px-6 py-3 text-sm font-medium text-gray-600">Denda</th><th class="px-6 py-3 text-sm font-medium text-gray-600">Status</th></tr></thead><tbody>{}</tbody></table></div></div>"#,
        loan_items
    );

    Ok(Html(member_page("Peminjaman Saya", &state.config.app_name, "", &content)))
}

// GET /member/favorites
pub async fn favorites(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    let user_id = match require_auth(&headers) {
        Ok(id) => id,
        Err(html) => return Ok(html),
    };

    let favs = Favorite::list_by_user(&state.db, &user_id).await?;
    let mut favorite_items = Vec::new();
    for f in favs {
        if let Some(book) = Book::find_by_id(&state.db, &f.book_id).await? {
            favorite_items.push(format!(
                r#"<div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><div class="h-48 bg-gray-100 flex items-center justify-center"><i class="fas fa-heart text-gray-300 text-3xl"></i></div><div class="p-4"><h3 class="font-semibold text-gray-900">{}</h3><p class="text-gray-500 text-sm">{}</p></div></div>"#,
                book.title, book.author
            ));
        }
    }

    let content = if favorite_items.is_empty() {
        r#"<h1 class="text-2xl font-bold text-gray-900 mb-6">Buku Favorit</h1><div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6"><div class="col-span-full text-center py-12"><i class="fas fa-heart text-gray-300 text-4xl mb-4"></i><h3 class="text-gray-900 font-medium">Belum ada favorit</h3><p class="text-gray-500">Tandai buku sebagai favorit untuk menemukannya lagi nanti.</p></div></div>"#.to_string()
    } else {
        format!(
            r#"<h1 class="text-2xl font-bold text-gray-900 mb-6">Buku Favorit</h1><div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">{}</div>"#,
            favorite_items.join("")
        )
    };

    Ok(Html(member_page("Favorit Saya", &state.config.app_name, "", &content)))
}

// POST /books/:id/favorite
pub async fn toggle_favorite(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let user_id = match require_auth(&headers) {
        Ok(id) => id,
        Err(html) => return Ok(Json(serde_json::json!({"error": "Login required"})).into_response()),
    };

    let book_id = id.clone();

    let _added = Favorite::toggle(&state.db, &user_id, &book_id).await?;
    let is_fav = Favorite::is_favorited(&state.db, &user_id, &book_id).await?;

    let accept = headers.get(axum::http::header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if accept.contains("application/json") {
        Ok(Json(serde_json::json!({
            "success": true,
            "favorited": is_fav,
            "message": if is_fav { "Ditambahkan ke favorit" } else { "Dihapus dari favorit" }
        })).into_response())
    } else {
        Ok(Redirect::to(&format!("/books/{}", id)).into_response())
    }
}

// POST /books/:id/loan
pub async fn request_loan(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let user_id = match require_auth(&headers) {
        Ok(id) => id,
        Err(_html) => return Ok(Redirect::to("/login").into_response()),
    };

    let book_id = id.clone();

    let book = Book::find_by_id(&state.db, &book_id).await?
        .ok_or_else(|| crate::errors::AppError::NotFound("Buku tidak ditemukan".to_string()))?;

    if book.available_copies <= 0 {
        return Err(crate::errors::AppError::BadRequest("Buku tidak tersedia untuk dipinjam".to_string()));
    }

    let _loan = Loan::create(&state.db, &user_id, &NewLoanInput { book_id }).await?;

    Ok(Redirect::to("/member/loans").into_response())
}
