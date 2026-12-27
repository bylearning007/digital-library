use axum::{
    extract::{State, Path, Query},
    http::HeaderMap,
    response::Json as AxumJson,
};
use serde::Deserialize;
use serde_json::json;
use crate::{state::AppState, errors::AppResult};
use crate::models::{
    reading_progress::ReadingProgress,
    favorite::Favorite,
    loan::Loan,
};

#[derive(Deserialize)]
pub struct AuthQuery {
    pub token: Option<String>,
}

#[derive(Deserialize)]
pub struct ProgressRequest {
    pub page: i32,
    pub percent: f64,
}

fn get_user_id_from_token(token: &str) -> Option<String> {
    if token.starts_with("session_") {
        Some(token.strip_prefix("session_").unwrap().to_string())
    } else {
        None
    }
}

fn resolve_user_id(headers: &HeaderMap, query: &AuthQuery) -> Option<String> {
    // Preferred for mobile/APK clients: Authorization: Bearer session_<id>
    if let Some(auth) = headers.get(axum::http::header::AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        let token = auth.strip_prefix("Bearer ").unwrap_or(auth).trim();
        if let Some(id) = get_user_id_from_token(token) {
            return Some(id);
        }
    }
    if let Some(token) = headers.get("x-api-token").and_then(|v| v.to_str().ok()) {
        if let Some(id) = get_user_id_from_token(token.trim()) {
            return Some(id);
        }
    }
    // Fallback (backwards compatible): ?token=session_<id>
    query.token.as_deref().and_then(get_user_id_from_token)
}

// GET /api/member/profile?token=session_<id>
pub async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let user_id = match resolve_user_id(&headers, &query) {
        Some(id) => id,
        None => return Ok(AxumJson(json!({ "success": false, "message": "Unauthorized" }))),
    };

    let user = crate::models::user::User::find_by_id(&state.db, &user_id).await?
        .ok_or_else(|| crate::errors::AppError::NotFound("Pengguna tidak ditemukan".to_string()))?;

    Ok(AxumJson(json!({
        "success": true,
        "data": {
            "id": user.id.to_string(),
            "email": user.email,
            "full_name": user.full_name,
            "phone": user.phone.unwrap_or_default(),
            "address": user.address.unwrap_or_default(),
            "role": user.role,
        }
    })))
}

// GET /api/member/loans?token=session_<id>
pub async fn loans(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let user_id = match resolve_user_id(&headers, &query) {
        Some(id) => id,
        None => return Ok(AxumJson(json!({ "success": false, "message": "Unauthorized" }))),
    };

    let loans = Loan::list_by_user(&state.db, &user_id).await?;
    let data: Vec<serde_json::Value> = loans.into_iter().map(|l| {
        json!({
            "id": l.id.to_string(),
            "book_title": l.book_title.unwrap_or_default(),
            "loan_date": l.loan_date.to_string(),
            "due_date": l.due_date.to_string(),
            "return_date": l.return_date.map(|d| d.to_string()).unwrap_or_default(),
            "fine_amount": l.fine_amount,
            "status": l.status,
        })
    }).collect();

    Ok(AxumJson(json!({ "success": true, "data": data })))
}

// GET /api/member/favorites?token=session_<id>
pub async fn favorites(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let user_id = match resolve_user_id(&headers, &query) {
        Some(id) => id,
        None => return Ok(AxumJson(json!({ "success": false, "message": "Unauthorized" }))),
    };

    let favs = Favorite::list_by_user(&state.db, &user_id).await?;
    let data: Vec<serde_json::Value> = favs.into_iter().map(|f| {
        json!({
            "id": f.id.to_string(),
            "book_id": f.book_id.to_string(),
            "created_at": f.created_at.to_string(),
        })
    }).collect();

    Ok(AxumJson(json!({ "success": true, "data": data })))
}

// POST /api/member/favorites/:book_id?token=session_<id>
pub async fn toggle_favorite(
    State(state): State<AppState>,
    Path(book_id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let user_id = match resolve_user_id(&headers, &query) {
        Some(id) => id,
        None => return Ok(AxumJson(json!({ "success": false, "message": "Unauthorized" }))),
    };

    let _added = Favorite::toggle(&state.db, &user_id, &book_id).await?;
    let is_fav = Favorite::is_favorited(&state.db, &user_id, &book_id).await?;

    Ok(AxumJson(json!({
        "success": true,
        "favorited": is_fav,
        "message": if is_fav { "Ditambahkan ke favorit" } else { "Dihapus dari favorit" }
    })))
}

// POST /api/member/reading-progress/:book_id?token=session_<id>
pub async fn update_progress(
    State(state): State<AppState>,
    Path(book_id): Path<String>,
    Query(query): Query<AuthQuery>,
    headers: HeaderMap,
    AxumJson(input): AxumJson<ProgressRequest>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let user_id = match resolve_user_id(&headers, &query) {
        Some(id) => id,
        None => return Ok(AxumJson(json!({ "success": false, "message": "Unauthorized" }))),
    };

    let _progress = ReadingProgress::upsert(&state.db, &user_id, &book_id, input.page, input.percent).await?;

    Ok(AxumJson(json!({
        "success": true,
        "message": "Progres baca tersimpan",
        "page": input.page,
        "percent": input.percent
    })))
}

// GET /api/member/reading-progress/:book_id?token=session_<id>
pub async fn get_progress(
    State(state): State<AppState>,
    Path(book_id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let user_id = match resolve_user_id(&headers, &query) {
        Some(id) => id,
        None => return Ok(AxumJson(json!({ "success": false, "message": "Unauthorized" }))),
    };

    let progress = ReadingProgress::get(&state.db, &user_id, &book_id).await?;

    Ok(AxumJson(json!({
        "success": true,
        "data": progress.map(|p| json!({
            "page": p.page,
            "percent": p.percent,
            "last_read_at": p.last_read_at.to_string(),
        }))
    })))
}
