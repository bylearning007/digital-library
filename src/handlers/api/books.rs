use axum::{
    extract::{State, Path, Query},
    response::Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use crate::{state::AppState, errors::AppResult};
use crate::models::book::Book;
use crate::models::category::Category;

#[derive(Deserialize)]
pub struct BookListQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Serialize)]
pub struct BookResponse {
    pub id: String,
    pub title: String,
    pub author: String,
    pub publisher: Option<String>,
    pub isbn: Option<String>,
    pub publication_year: Option<i32>,
    pub cover_image: Option<String>,
    pub file_path: Option<String>,
    pub synopsis: Option<String>,
    pub is_digital: bool,
    pub status: String,
    pub available_copies: i32,
    pub total_copies: i32,
    pub category: Option<crate::models::category::CategoryResponse>,
    pub views_count: i64,
}

#[derive(Serialize)]
pub struct CategoryResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
}

// GET /api/books
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<BookListQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * per_page;

    let books = Book::list(
        &state.db,
        query.q.as_deref(),
        query.category.as_deref(),
        per_page,
        offset,
    ).await?;

    let total = Book::count(&state.db, query.q.as_deref(), query.category.as_deref()).await?;

    let book_responses: Vec<serde_json::Value> = books.into_iter().map(|b| {
        json!({
            "id": b.id.to_string(),
            "title": b.title,
            "author": b.author,
            "publisher": b.publisher,
            "isbn": b.isbn,
            "publication_year": b.publication_year,
            "cover_image": b.cover_image,
            "file_path": b.file_path,
            "synopsis": b.synopsis,
            "is_digital": b.is_digital,
            "status": b.status,
            "available_copies": b.available_copies,
            "total_copies": b.total_copies,
            "category": b.category_name.as_ref().map(|name| {
                let slug = b.category_slug.as_deref().unwrap_or("");
                json!({ "name": name, "slug": slug })
            }),
            "views_count": b.views_count,
        })
    }).collect();

    Ok(Json(json!({
        "success": true,
        "data": book_responses,
        "pagination": {
            "page": page,
            "per_page": per_page,
            "total": total,
            "total_pages": ((total as f64) / (per_page as f64)).ceil() as i64,
        }
    })))
}

// GET /api/books/:id
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    Book::increment_views(&state.db, &id).await?;
    let book = Book::find_by_id(&state.db, &id).await?
        .ok_or_else(|| crate::errors::AppError::NotFound("Buku tidak ditemukan".to_string()))?;

    Ok(Json(json!({
        "success": true,
        "data": {
            "id": book.id.to_string(),
            "title": book.title,
            "author": book.author,
            "publisher": book.publisher,
            "isbn": book.isbn,
            "publication_year": book.publication_year,
            "cover_image": book.cover_image,
            "file_path": book.file_path,
            "synopsis": book.synopsis,
            "is_digital": book.is_digital,
            "status": book.status,
            "available_copies": book.available_copies,
            "total_copies": book.total_copies,
            "category_name": book.category_name,
            "category_slug": book.category_slug,
            "views_count": book.views_count,
        }
    })))
}

// GET /api/search
pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<BookListQuery>,
) -> AppResult<Json<serde_json::Value>> {
    // Same as list but ensures q is present
    if query.q.is_none() {
        return Ok(Json(json!({
            "success": true,
            "data": [],
            "pagination": { "page": 1, "per_page": 20, "total": 0, "total_pages": 0 }
        })));
    }
    list(State(state), Query(query)).await
}

// GET /api/categories
pub async fn categories(
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let cats = Category::list(&state.db).await?;
    let data: Vec<serde_json::Value> = cats.into_iter().map(|c| {
        json!({ "id": c.id.to_string(), "name": c.name, "slug": c.slug })
    }).collect();

    Ok(Json(json!({ "success": true, "data": data })))
}

// GET /api/books/:id/read
pub async fn read_url(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    // Return URL to the web reader
    Ok(Json(json!({
        "success": true,
        "reader_url": format!("/books/{}/read", id)
    })))
}
