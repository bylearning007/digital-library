use axum::{
    extract::{State, Form},
    response::{Html, Redirect, IntoResponse},
};
use crate::{state::AppState, errors::AppResult};
use crate::models::user::{RegisterInput, LoginInput, User};
use bcrypt::hash;

fn auth_page(title: &str, app_name: &str, content: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="id"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>{} - {}</title>
<link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
<link href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css" rel="stylesheet">
<link href="/static/css/output.css" rel="stylesheet">
</head><body class="bg-gray-50"><div class="max-w-md mx-auto py-12 px-4 sm:px-6 lg:px-8"><div class="bg-white p-8 rounded-xl shadow-sm border border-gray-200">{}</div></div></body></html>"#,
        title, app_name, content
    )
}

// GET /login
pub async fn login_form(State(state): State<AppState>) -> AppResult<Html<String>> {
    let error_html = "";
    let content = format!(
        r#"<div class="text-center mb-8"><div class="bg-blue-100 text-blue-600 p-3 rounded-lg inline-block mb-4"><i class="fas fa-sign-in-alt text-xl"></i></div><h2 class="text-2xl font-bold text-gray-900">Masuk ke Akun</h2><p class="text-gray-600 mt-2">Masuk untuk mengakses fitur anggota</p></div>{}<form method="POST" action="/login" class="space-y-4"><div><label class="block text-sm font-medium text-gray-700 mb-1">Email</label><input type="email" name="email" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Password</label><input type="password" name="password" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><button type="submit" class="w-full py-3 bg-blue-600 text-white font-bold rounded-lg hover:bg-blue-700 transition">Masuk</button></form><p class="mt-6 text-center text-sm text-gray-600">Belum punya akun? <a href="/register" class="text-blue-600 hover:text-blue-700 font-medium">Daftar gratis</a></p><p class="mt-2 text-center text-sm text-gray-500">Ingat: Anda tidak perlu masuk untuk membaca buku di katalog publik.</p>"#,
        error_html
    );
    Ok(Html(auth_page("Masuk", &state.config.app_name, &content)))
}

// POST /login
pub async fn login(
    State(state): State<AppState>,
    Form(input): Form<LoginInput>,
) -> AppResult<impl IntoResponse> {
    match User::verify_password(&state.db, &input.email, &input.password).await? {
        Some(user) => {
            let session_value = format!("user_id={}", user.id);
            Ok((
                [(axum::http::header::SET_COOKIE, format!("session={}; Path=/; HttpOnly; Max-Age=86400", session_value))],
                Redirect::to("/member/dashboard"),
            ).into_response())
        }
        None => {
            let error_html = r#"<div class="bg-red-50 border border-red-200 text-red-700 px-4 py-3 rounded mb-6 text-sm">Email atau password salah</div>"#;
            let content = format!(
                r#"<div class="text-center mb-8"><div class="bg-blue-100 text-blue-600 p-3 rounded-lg inline-block mb-4"><i class="fas fa-sign-in-alt text-xl"></i></div><h2 class="text-2xl font-bold text-gray-900">Masuk ke Akun</h2><p class="text-gray-600 mt-2">Masuk untuk mengakses fitur anggota</p></div>{}<form method="POST" action="/login" class="space-y-4"><div><label class="block text-sm font-medium text-gray-700 mb-1">Email</label><input type="email" name="email" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Password</label><input type="password" name="password" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><button type="submit" class="w-full py-3 bg-blue-600 text-white font-bold rounded-lg hover:bg-blue-700 transition">Masuk</button></form><p class="mt-6 text-center text-sm text-gray-600">Belum punya akun? <a href="/register" class="text-blue-600 hover:text-blue-700 font-medium">Daftar gratis</a></p>"#,
                error_html
            );
            Ok(Html(auth_page("Masuk", &state.config.app_name, &content)).into_response())
        }
    }
}

// GET /register
pub async fn register_form(State(state): State<AppState>) -> AppResult<Html<String>> {
    let content = format!(
        r#"<div class="text-center mb-8"><div class="bg-green-100 text-green-600 p-3 rounded-lg inline-block mb-4"><i class="fas fa-user-plus text-xl"></i></div><h2 class="text-2xl font-bold text-gray-900">Daftar Anggota</h2><p class="text-gray-600 mt-2">Buat akun untuk fitur tambahan</p></div><form method="POST" action="/register" class="space-y-4"><div><label class="block text-sm font-medium text-gray-700 mb-1">Nama Lengkap</label><input type="text" name="full_name" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Email</label><input type="email" name="email" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Password (min. 6 karakter)</label><input type="password" name="password" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Nomor Telepon (opsional)</label><input type="text" name="phone" class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><button type="submit" class="w-full py-3 bg-green-600 text-white font-bold rounded-lg hover:bg-green-700 transition">Daftar</button></form><p class="mt-6 text-center text-sm text-gray-600">Sudah punya akun? <a href="/login" class="text-blue-600 hover:text-blue-700 font-medium">Masuk di sini</a></p><p class="mt-2 text-center text-sm text-gray-500">Keanggunaan bersifat opsional — Anda masih bisa membaca semua buku digital tanpa login.</p>"#
    );
    Ok(Html(auth_page("Daftar", &state.config.app_name, &content)))
}

// POST /register
pub async fn register(
    State(state): State<AppState>,
    Form(input): Form<RegisterInput>,
) -> AppResult<impl IntoResponse> {
    if User::find_by_email(&state.db, &input.email).await?.is_some() {
        let content = format!(
            r#"<div class="text-center mb-8"><div class="bg-green-100 text-green-600 p-3 rounded-lg inline-block mb-4"><i class="fas fa-user-plus text-xl"></i></div><h2 class="text-2xl font-bold text-gray-900">Daftar Anggota</h2><p class="text-gray-600 mt-2">Buat akun untuk fitur tambahan</p></div><div class="bg-red-50 border border-red-200 text-red-700 px-4 py-3 rounded mb-6 text-sm">Email sudah terdaftar</div><form method="POST" action="/register" class="space-y-4"><div><label class="block text-sm font-medium text-gray-700 mb-1">Nama Lengkap</label><input type="text" name="full_name" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Email</label><input type="email" name="email" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Password (min. 6 karakter)</label><input type="password" name="password" required class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><div><label class="block text-sm font-medium text-gray-700 mb-1">Nomor Telepon (opsional)</label><input type="text" name="phone" class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 outline-none"></div><button type="submit" class="w-full py-3 bg-green-600 text-white font-bold rounded-lg hover:bg-green-700 transition">Daftar</button></form>"#
        );
        return Ok(Html(auth_page("Daftar", &state.config.app_name, &content)).into_response());
    }

    let password_hash = hash(&input.password, state.config.bcrypt_cost).map_err(|e| {
        crate::errors::AppError::Internal(format!("Gagal hash password: {}", e))
    })?;

    let _user = User::create(&state.db, &input, &password_hash).await?;

    Ok(Redirect::to("/login?status=registered").into_response())
}

// POST /logout
pub async fn logout() -> impl IntoResponse {
    (
        [(axum::http::header::SET_COOKIE, "session=; Path=/; HttpOnly; Max-Age=0".to_string())],
        Redirect::to("/"),
    ).into_response()
}
