use axum::{
    extract::{State, Path},
    http::HeaderMap,
    response::{Html, Redirect},
};
use crate::{state::AppState, errors::AppResult};
use crate::models::loan::Loan;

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

fn librarian_page(title: &str, app_name: &str, content: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="id"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>{} - {}</title>
<link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
<link href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css" rel="stylesheet">
<link href="/static/css/output.css" rel="stylesheet">
</head><body class="bg-gray-50"><nav class="bg-white shadow-sm border-b border-gray-200 sticky top-0 z-50"><div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8"><div class="flex justify-between h-16 items-center"><div class="flex items-center gap-2"><div class="bg-blue-600 p-2 rounded-lg"><i class="fas fa-book-open text-white text-xl"></i></div><span class="font-bold text-xl text-gray-900">{}</span></div><div class="hidden md:flex items-center space-x-8"><a href="/" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Beranda</a><a href="/catalog" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Katalog</a><a href="/librarian/loans" class="text-blue-600 font-medium px-3 py-2 rounded-md">Peminjaman</a><a href="/admin/dashboard" class="text-gray-600 hover:text-blue-600 font-medium px-3 py-2 rounded-md">Admin</a><a href="/logout" class="text-red-600 hover:text-red-700 font-medium px-3 py-2 rounded-md" onclick="if(!confirm('Keluar?')) return false;">Keluar</a></div></div></div></nav><div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8"><h1 class="text-2xl font-bold text-gray-900 mb-6">{}</h1>{}</div></body></html>"#,
        title, app_name, app_name, title, content
    )
}

// GET /librarian/loans
pub async fn loans(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let loans = Loan::list_active(&state.db).await?;
    let loan_items: String = if loans.is_empty() {
        r#"<tr><td colspan="5" class="px-6 py-4 text-center text-gray-500">Tidak ada peminjaman aktif</td></tr>"#.to_string()
    } else {
        loans.into_iter().map(|l| {
            let status_class = if l.status == "overdue" { "bg-red-100 text-red-700" } else { "bg-blue-100 text-blue-700" };
            format!(
                r#"<tr class="border-b border-gray-100"><td class="px-6 py-4 text-gray-900 font-medium">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4"><span class="px-2 py-1 {} text-xs font-medium rounded">{}</span></td><td class="px-6 py-4"><form method="POST" action="/librarian/loans/{}/return" class="inline"><button type="submit" class="px-3 py-1 bg-green-600 text-white text-xs rounded hover:bg-green-700">Kembalikan</button></form></td></tr>"#,
                l.book_title.unwrap_or_default(),
                l.user_email.unwrap_or_default(),
                l.due_date,
                status_class,
                l.status,
                l.id
            )
        }).collect::<Vec<_>>().join("")
    };

    let content = format!(
        r#"<div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><table class="w-full text-left text-sm"><thead class="bg-gray-50"><tr><th class="px-6 py-3 font-medium text-gray-600">Buku</th><th class="px-6 py-3 font-medium text-gray-600">Anggota</th><th class="px-6 py-3 font-medium text-gray-600">Jatuh Tempo</th><th class="px-6 py-3 font-medium text-gray-600">Status</th><th class="px-6 py-3 font-medium text-gray-600">Aksi</th></tr></thead><tbody>{}</tbody></table></div>"#,
        loan_items
    );

    Ok(Html(librarian_page("Kelola Peminjaman", &state.config.app_name, &content)))
}

// GET /librarian/returns
pub async fn returns(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Html<String>> {
    if get_user_id_from_session(&headers).is_none() {
        return Ok(Html("<script>window.location.href='/login';</script>".to_string()));
    }

    let loans = Loan::list_active(&state.db).await?;
    let loan_items: String = if loans.is_empty() {
        r#"<tr><td colspan="5" class="px-6 py-4 text-center text-gray-500">Tidak ada pengembalian tertunda</td></tr>"#.to_string()
    } else {
        loans.into_iter().map(|l| {
            format!(
                r#"<tr class="border-b border-gray-100"><td class="px-6 py-4 text-gray-900 font-medium">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">{}</td><td class="px-6 py-4 text-gray-600">Rp {}</td><td class="px-6 py-4"><form method="POST" action="/librarian/loans/{}/return" class="inline"><button type="submit" class="px-3 py-1 bg-green-600 text-white text-xs rounded hover:bg-green-700">Proses Kembali</button></form></td></tr>"#,
                l.book_title.unwrap_or_default(),
                l.user_email.unwrap_or_default(),
                l.due_date,
                l.fine_amount,
                l.id
            )
        }).collect::<Vec<_>>().join("")
    };

    let content = format!(
        r#"<div class="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden"><table class="w-full text-left text-sm"><thead class="bg-gray-50"><tr><th class="px-6 py-3 font-medium text-gray-600">Buku</th><th class="px-6 py-3 font-medium text-gray-600">Anggota</th><th class="px-6 py-3 font-medium text-gray-600">Jatuh Tempo</th><th class="px-6 py-3 font-medium text-gray-600">Denda</th><th class="px-6 py-3 font-medium text-gray-600">Aksi</th></tr></thead><tbody>{}</tbody></table></div>"#,
        loan_items
    );

    Ok(Html(librarian_page("Proses Pengembalian", &state.config.app_name, &content)))
}

// POST /librarian/loans/:id/return
pub async fn process_return(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Redirect> {
    Loan::return_book(&state.db, &id).await?;
    Ok(Redirect::to("/librarian/loans"))
}
