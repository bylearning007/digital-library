use axum::{
    extract::{State, Path},
    http::HeaderMap,
    response::{Html, Redirect, IntoResponse},
    Form,
};
use serde::Deserialize;
use crate::{state::AppState, errors::AppResult};
use crate::models::{book::{Book, NewBookInput}, category::Category, donation::Donation};
use crate::utils::html::escape_html;

#[derive(Deserialize)]
pub struct BookForm {
    pub category_id: Option<String>,
    pub title: String,
    pub author: String,
    pub publisher: Option<String>,
    pub isbn: Option<String>,
    pub publication_year: Option<i32>,
    pub total_copies: i32,
    pub synopsis: Option<String>,
    pub is_digital: bool,
}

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

fn admin_page(title: &str, app_name: &str, content: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="id"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>{} - {}</title>
<link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
<link href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css" rel="stylesheet">
<link href="/static/css/output.css" rel="stylesheet">
</head><body class="bg-gray-50"><nav class="bg-white shadow-sm border-b border-gray-200 sticky top-0 z-50"><div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8"><div class="flex justify-between h-16 items-center"><div class="flex items-center gap-2"><div class="bg-blue-600 p-2 rounded-lg"><i class="fas fa-book-open text-white text-xl"></i></div><span class="font-bold text-xl text-gray-900">{}</span></div><div class="hidden md:flex items-center space-x-8"><a href="/" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Beranda</a><a href="/catalog" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Katalog</a><a href="/admin/books" class="text-blue-600 font-medium px-3 py-2 rounded-md">Kelola Buku</a><a href="/admin/members" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Anggota</a><a href="/librarian/loans" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Peminjaman</a><a href="/logout" class="text-red-600 hover:text-red-700 font-medium px-3 py-2 rounded-md" onclick="if(!confirm('Keluar?')) return false;">Keluar</a></div></div></div></nav><div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8"><h1 class="text-2xl font-bold text-gray-900 mb-6">{}</h1>{}</div></body></html>"#,
        title, app_name, app_name, title, content
    )
}

// GET /admin/dashboard
pub async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let total_books: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM books")
        .fetch_one(&state.db).await?;
    let total_members: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'member'")
        .fetch_one(&state.db).await?;
    let active_loans: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM loans WHERE status = 'active'")
        .fetch_one(&state.db).await?;
    let total_donations = Donation::total_completed(&state.db).await.unwrap_or(0);

    let content = format!(
        r#"<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8"><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-100"><div class="text-xs text-gray-500 uppercase mb-1">Total Buku</div><div class="text-2xl font-bold text-gray-900">{}</div></div><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-100"><div class="text-xs text-gray-500 uppercase mb-1">Total Anggota</div><div class="text-2xl font-bold text-gray-900">{}</div></div><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-100"><div class="text-xs text-gray-500 uppercase mb-1">Peminjaman Aktif</div><div class="text-2xl font-bold text-gray-900">{}</div></div><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-100"><div class="text-xs text-gray-500 uppercase mb-1">Total Donasi</div><div class="text-2xl font-bold text-gray-900">Rp {}</div></div></div><div class="grid grid-cols-1 lg:grid-cols-3 gap-6"><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-200"><h3 class="font-bold text-gray-900 mb-4">Menu Cepat</h3><ul class="space-y-2"><li><a href="/admin/books" class="block px-4 py-2 text-blue-600 hover:bg-blue-50 rounded">Kelola Buku</a></li><li><a href="/admin/categories" class="block px-4 py-2 text-blue-600 hover:bg-blue-50 rounded">Kategori</a></li><li><a href="/admin/members" class="block px-4 py-2 text-blue-600 hover:bg-blue-50 rounded">Anggota</a></li><li><a href="/librarian/loans" class="block px-4 py-2 text-blue-600 hover:bg-blue-50 rounded">Peminjaman</a></li><li><a href="/admin/donations" class="block px-4 py-2 text-blue-600 hover:bg-blue-50 rounded">Verifikasi Donasi</a></li><li><a href="/admin/reports" class="block px-4 py-2 text-blue-600 hover:bg-blue-50 rounded">Laporan</a></li></ul></div></div>"#,
        total_books, total_members, active_loans, total_donations
    );

    Ok(Html(admin_page("Dashboard Admin", &state.config.app_name, &content)))
}

// GET /admin/books
pub async fn books(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let books = Book::list(&state.db, None, None, 1000, 0).await?;
    let rows: String = if books.is_empty() {
        r#"<tr><td colspan="7" class="px-6 py-4 text-center text-gray-500">Belum ada buku</td></tr>"#.to_string()
    } else {
        books.into_iter().map(|b| {
            format!(
                r#"<tr class="border-b border-gray-100 hover:bg-gray-50"><td class="px-6 py-4">{}</td><td class="px-6 py-4 font-medium text-gray-900">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4">{}</td><td class="px-6 py-4"><a href="/admin/books/{}/edit" class="text-blue-600 text-sm hover:underline">Edit</a> <form method="POST" action="/admin/books/{}/delete" class="inline" onsubmit="return confirm('Hapus buku ini?')"><button type="submit" class="text-red-600 text-sm hover:underline">Hapus</button></form></td></tr>"#,
                if let Some(cover) = &b.cover_image { format!(r#"<img src="{}" class="w-10 h-10 object-cover rounded">"#, cover) } else { r#"<div class="w-10 h-10 bg-gray-200 rounded flex items-center justify-center"><i class="fas fa-book text-gray-400 text-xs"></i></div>"#.to_string() },
                b.title, b.author, b.category_name.unwrap_or_default(),
                format!("{} / {}", b.available_copies, b.total_copies),
                if b.is_digital { r#"<span class="text-xs bg-blue-100 text-blue-700 px-2 py-0.5 rounded">Ya</span>"#.to_string() } else { r#"<span class="text-xs bg-gray-100 text-gray-600 px-2 py-0.5 rounded">Tidak</span>"#.to_string() },
                b.id, b.id
            )
        }).collect::<Vec<_>>().join("")
    };

    let content = format!(
        r#"<div class="flex justify-between items-center mb-8"><a href="/admin/books/new" class="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 text-sm">+ Tambah Buku</a></div><div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><table class="w-full text-left text-sm"><thead class="bg-gray-50"><tr><th class="px-6 py-3 font-medium text-gray-600">Sampul</th><th class="px-6 py-3 font-medium text-gray-600">Judul</th><th class="px-6 py-3 font-medium text-gray-600">Penulis</th><th class="px-6 py-3 font-medium text-gray-600">Kategori</th><th class="px-6 py-3 font-medium text-gray-600">Stok</th><th class="px-6 py-3 font-medium text-gray-600">Digital</th><th class="px-6 py-3 font-medium text-gray-600">Aksi</th></tr></thead><tbody>{}</tbody></table></div>"#,
        rows
    );

    Ok(Html(admin_page("Kelola Buku", &state.config.app_name, &content)))
}

// GET /admin/books/new
pub async fn new_book_form(State(state): State<AppState>) -> AppResult<Html<String>> {
    let categories = Category::list(&state.db).await?;
    let options: String = categories.iter().map(|c| {
        format!(r#"<option value="{}">{}</option>"#, c.id, c.name)
    }).collect();

    let html = format!(
        r#"<div class="max-w-2xl mx-auto"><form method="POST" action="/admin/books" class="bg-white p-6 rounded shadow space-y-4"><div><label class="block text-sm font-medium">Kategori</label><select name="category_id" class="w-full border p-2 rounded"><option value="">Pilih kategori</option>{}</select></div><div><label class="block text-sm font-medium">Judul Buku *</label><input type="text" name="title" required class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Penulis *</label><input type="text" name="author" required class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Penerbit</label><input type="text" name="publisher" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">ISBN</label><input type="text" name="isbn" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Tahun Terbit</label><input type="number" name="publication_year" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Total Stok</label><input type="number" name="total_copies" value="1" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Sinopsis</label><textarea name="synopsis" class="w-full border p-2 rounded" rows="3"></textarea></div><div class="flex items-center"><label class="flex items-center"><input type="checkbox" name="is_digital" value="true" class="mr-2"> Buku Digital (PDF/EPUB)</label></div><button type="submit" class="bg-blue-600 text-white px-6 py-2 rounded hover:bg-blue-700">Simpan</button></form><p class="mt-4 text-sm text-gray-500"><a href="/admin/books" class="text-blue-600 hover:underline">← Kembali ke Daftar Buku</a></p></div>"#,
        options
    );

    Ok(Html(admin_page("Tambah Buku", &state.config.app_name, &html)))
}

// POST /admin/books
pub async fn create_book(
    State(state): State<AppState>,
    Form(input): Form<crate::handlers::admin::BookForm>,
) -> AppResult<impl IntoResponse> {
    let category_id = input.category_id.filter(|s| !s.trim().is_empty());

    let new_input = NewBookInput {
        category_id,
        title: input.title,
        author: input.author,
        publisher: input.publisher,
        isbn: input.isbn,
        publication_year: input.publication_year,
        total_copies: input.total_copies,
        synopsis: input.synopsis,
        is_digital: input.is_digital,
    };

    Book::create(&state.db, &new_input, None, None).await?;
    Ok(Redirect::to("/admin/books").into_response())
}

// GET /admin/books/:id/edit
pub async fn edit_book_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }
    let book = Book::find_by_id(&state.db, &id).await?
        .ok_or_else(|| crate::errors::AppError::NotFound("Buku tidak ditemukan".to_string()))?;
    let categories = Category::list(&state.db).await?;
    let options: String = categories.iter().map(|c| {
        let selected = if book.category_id.as_deref() == Some(c.id.as_str()) { " selected" } else { "" };
        format!(r##"<option value="{}"{}>{}</option>"##, escape_html(&c.id), selected, escape_html(&c.name))
    }).collect();
    let checked = if book.is_digital { " checked" } else { "" };
    let html = format!(
        r##"<div class="max-w-2xl mx-auto"><form method="POST" action="/admin/books/{}/edit" class="bg-white p-6 rounded shadow space-y-4"><div><label class="block text-sm font-medium">Kategori</label><select name="category_id" class="w-full border p-2 rounded"><option value="">Pilih kategori</option>{}</select></div><div><label class="block text-sm font-medium">Judul Buku *</label><input type="text" name="title" required value="{}" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Penulis *</label><input type="text" name="author" required value="{}" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Penerbit</label><input type="text" name="publisher" value="{}" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">ISBN</label><input type="text" name="isbn" value="{}" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Tahun Terbit</label><input type="number" name="publication_year" value="{}" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Total Stok</label><input type="number" name="total_copies" value="{}" class="w-full border p-2 rounded"></div><div><label class="block text-sm font-medium">Sinopsis</label><textarea name="synopsis" class="w-full border p-2 rounded" rows="3">{}</textarea></div><div class="flex items-center"><label class="flex items-center"><input type="checkbox" name="is_digital" value="true"{} class="mr-2"> Buku Digital (PDF/EPUB)</label></div><button type="submit" class="bg-blue-600 text-white px-6 py-2 rounded hover:bg-blue-700">Simpan Perubahan</button></form><p class="mt-4 text-sm text-gray-500"><a href="/admin/books" class="text-blue-600 hover:underline">← Kembali ke Daftar Buku</a></p></div>"##,
        escape_html(&id), options,
        escape_html(&book.title), escape_html(&book.author),
        escape_html(book.publisher.as_deref().unwrap_or("")),
        escape_html(book.isbn.as_deref().unwrap_or("")),
        book.publication_year.unwrap_or_default(),
        book.total_copies,
        escape_html(book.synopsis.as_deref().unwrap_or("")),
        checked,
    );
    Ok(Html(admin_page("Edit Buku", &state.config.app_name, &html)))
}

// POST /admin/books/:id/edit
pub async fn update_book(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(input): Form<BookForm>,
) -> AppResult<impl IntoResponse> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    let category_id = input.category_id.filter(|s| !s.trim().is_empty());
    let new_input = NewBookInput {
        category_id,
        title: input.title,
        author: input.author,
        publisher: input.publisher,
        isbn: input.isbn,
        publication_year: input.publication_year,
        total_copies: input.total_copies,
        synopsis: input.synopsis,
        is_digital: input.is_digital,
    };
    Book::update(&state.db, &id, &new_input, None, None).await?;
    Ok(Redirect::to("/admin/books").into_response())
}

// POST /admin/books/:id/delete
pub async fn delete_book(State(state): State<AppState>, Path(id): Path<String>) -> AppResult<impl IntoResponse> {
    Book::delete(&state.db, &id).await?;
    Ok(Redirect::to("/admin/books").into_response())
}

// GET /admin/categories
pub async fn categories(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let categories = Category::list(&state.db).await?;
    let items: String = if categories.is_empty() {
        r#"<li class="py-4 text-center text-gray-500">Belum ada kategori</li>"#.to_string()
    } else {
        categories.iter().map(|c| {
            format!(r#"<li class="py-4 flex justify-between items-center border-b border-gray-50"><span class="text-gray-900 font-medium">{}</span><span class="text-xs text-gray-400">{}</span></li>"#, c.name, c.slug)
        }).collect::<Vec<_>>().join("")
    };

    let content = format!(
        r#"<div class="max-w-lg mx-auto"><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-200"><ul class="divide-y divide-gray-100">{}</ul></div></div>"#,
        items
    );

    Ok(Html(admin_page("Kategori", &state.config.app_name, &content)))
}

// GET /admin/members
pub async fn members(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let members = sqlx::query_as::<_, crate::models::user::User>(
        "SELECT * FROM users WHERE role = 'member' ORDER BY created_at DESC"
    ).fetch_all(&state.db).await?;

    let rows: String = if members.is_empty() {
        r#"<tr><td colspan="4" class="px-6 py-4 text-center text-gray-500">Belum ada anggota</td></tr>"#.to_string()
    } else {
        members.into_iter().map(|m| {
            format!(
                r#"<tr class="border-b border-gray-100"><td class="px-6 py-4 text-gray-900 font-medium">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4"><span class="px-2 py-1 {} text-xs font-medium rounded">{}</span></td><td class="px-6 py-4 text-gray-600">{}</td></tr>"#,
                m.full_name, m.email,
                if m.role == "admin" { "bg-purple-100 text-purple-700" } else { "bg-blue-100 text-blue-700" },
                m.role, m.created_at
            )
        }).collect::<Vec<_>>().join("")
    };

    let content = format!(
        r#"<div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><table class="w-full text-left text-sm"><thead class="bg-gray-50"><tr><th class="px-6 py-3 font-medium text-gray-600">Nama</th><th class="px-6 py-3 font-medium text-gray-600">Email</th><th class="px-6 py-3 font-medium text-gray-600">Role</th><th class="px-6 py-3 font-medium text-gray-600">Diterbitkan</th></tr></thead><tbody>{}</tbody></table></div>"#,
        rows
    );

    Ok(Html(admin_page("Daftar Anggota", &state.config.app_name, &content)))
}

// GET /admin/reports
pub async fn reports(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let total_books: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM books")
        .fetch_one(&state.db).await?;
    let total_members: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'member'")
        .fetch_one(&state.db).await?;
    let active_loans: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM loans WHERE status = 'active'")
        .fetch_one(&state.db).await?;
    let total_donations = Donation::total_completed(&state.db).await.unwrap_or(0);
    let pending_donations = Donation::count_by_status(&state.db, "pending").await.unwrap_or(0);

    let content = format!(
        r#"<div class="max-w-2xl mx-auto"><div class="bg-white p-6 rounded-xl shadow-sm border border-gray-200"><div class="space-y-4"><div class="flex justify-between items-center p-4 bg-gray-50 rounded-lg"><span class="text-gray-700">Total Koleksi Buku</span><span class="font-bold text-gray-900">{}</span></div><div class="flex justify-between items-center p-4 bg-gray-50 rounded-lg"><span class="text-gray-700">Total Anggota</span><span class="font-bold text-gray-900">{}</span></div><div class="flex justify-between items-center p-4 bg-gray-50 rounded-lg"><span class="text-gray-700">Peminjaman Aktif</span><span class="font-bold text-gray-900">{}</span></div><div class="flex justify-between items-center p-4 bg-gray-50 rounded-lg"><span class="text-gray-700">Total Donasi Terkumpul</span><span class="font-bold text-gray-900">Rp {}</span></div><div class="flex justify-between items-center p-4 bg-amber-50 rounded-lg"><span class="text-gray-700">Donasi Menunggu Verifikasi</span><span class="font-bold text-gray-900">{} <a href="/admin/donations" class="text-blue-600 text-sm hover:underline ml-2">Verifikasi →</a></span></div></div></div></div>"#,
        total_books, total_members, active_loans, total_donations, pending_donations
    );

    Ok(Html(admin_page("Laporan", &state.config.app_name, &content)))
}

// GET /admin/donations - Verifikasi donasi masuk
pub async fn donations(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let items = Donation::list_all(&state.db, 200, 0).await?;
    let pending_count = Donation::count_by_status(&state.db, "pending").await.unwrap_or(0);
    let completed_total = Donation::total_completed(&state.db).await.unwrap_or(0);

    let rows: String = if items.is_empty() {
        r##"<tr><td colspan="7" class="px-6 py-4 text-center text-gray-500">Belum ada donasi masuk</td></tr>"##.to_string()
    } else {
        items.into_iter().map(|d| {
            let (badge, actions) = match d.status.as_str() {
                "completed" => ("bg-green-100 text-green-700", String::new()),
                "cancelled" => ("bg-red-100 text-red-700", String::new()),
                _ => (
                    "bg-amber-100 text-amber-800",
                    format!(
                        r##"<form method="POST" action="/admin/donations/{}/complete" class="inline" onsubmit="return confirm('Tandai donasi ini sebagai diterima?')"><button type="submit" class="px-3 py-1 bg-green-600 text-white text-xs rounded hover:bg-green-700">Terima</button></form> <form method="POST" action="/admin/donations/{}/cancel" class="inline" onsubmit="return confirm('Tolak donasi ini?')"><button type="submit" class="px-3 py-1 bg-red-600 text-white text-xs rounded hover:bg-red-700">Tolak</button></form>"##,
                        escape_html(&d.id), escape_html(&d.id)
                    ),
                ),
            };
            format!(
                r##"<tr class="border-b border-gray-100 hover:bg-gray-50"><td class="px-6 py-4 text-gray-900 font-medium">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-900 font-medium">Rp {} {}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600 max-w-xs truncate" title="{}">{}</td><td class="px-6 py-4"><span class="px-2 py-1 {} text-xs font-medium rounded">{}</span></td><td class="px-6 py-4 whitespace-nowrap">{}</td></tr>"##,
                escape_html(d.donor_name.as_deref().unwrap_or("-")),
                escape_html(d.donor_email.as_deref().unwrap_or("-")),
                d.amount,
                escape_html(&d.currency),
                escape_html(&d.method),
                escape_html(d.message.as_deref().unwrap_or("")),
                escape_html(d.message.as_deref().unwrap_or("-")),
                badge,
                escape_html(&d.status),
                actions,
            )
        }).collect::<Vec<_>>().join("")
    };

    let content = format!(
        r##"<div class="grid grid-cols-1 md:grid-cols-2 gap-6 mb-6"><div class="bg-amber-50 border border-amber-200 p-6 rounded-xl"><div class="text-xs text-amber-700 uppercase font-semibold mb-1">Menunggu Verifikasi</div><div class="text-2xl font-bold text-amber-900">{} donasi</div></div><div class="bg-green-50 border border-green-200 p-6 rounded-xl"><div class="text-xs text-green-700 uppercase font-semibold mb-1">Total Donasi Diterima</div><div class="text-2xl font-bold text-green-900">Rp {}</div></div></div><div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><div class="overflow-x-auto"><table class="w-full text-left text-sm"><thead class="bg-gray-50"><tr><th class="px-6 py-3 font-medium text-gray-600">Donatur</th><th class="px-6 py-3 font-medium text-gray-600">Email</th><th class="px-6 py-3 font-medium text-gray-600">Nominal</th><th class="px-6 py-3 font-medium text-gray-600">Metode</th><th class="px-6 py-3 font-medium text-gray-600">Pesan</th><th class="px-6 py-3 font-medium text-gray-600">Status</th><th class="px-6 py-3 font-medium text-gray-600">Verifikasi</th></tr></thead><tbody>{}</tbody></table></div></div>"##,
        pending_count, completed_total, rows
    );

    Ok(Html(admin_page("Verifikasi Donasi", &state.config.app_name, &content)))
}

// POST /admin/donations/:id/complete
pub async fn complete_donation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<impl IntoResponse> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    if !Donation::set_status(&state.db, &id, "completed").await? {
        return Err(crate::errors::AppError::NotFound(
            "Donasi tidak ditemukan atau sudah diverifikasi".to_string(),
        ));
    }
    Ok(Redirect::to("/admin/donations").into_response())
}

// POST /admin/donations/:id/cancel
pub async fn cancel_donation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<impl IntoResponse> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    if !Donation::set_status(&state.db, &id, "cancelled").await? {
        return Err(crate::errors::AppError::NotFound(
            "Donasi tidak ditemukan atau sudah diverifikasi".to_string(),
        ));
    }
    Ok(Redirect::to("/admin/donations").into_response())
}
