use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Book {
    pub id: String,
    pub category_id: Option<String>,
    pub title: String,
    pub author: String,
    pub publisher: Option<String>,
    pub isbn: Option<String>,
    pub publication_year: Option<i32>,
    pub total_copies: i32,
    pub available_copies: i32,
    pub cover_image: Option<String>,
    pub file_path: Option<String>,
    pub synopsis: Option<String>,
    pub is_digital: bool,
    pub status: String,
    pub views_count: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub category_name: Option<String>,
    pub category_slug: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NewBookInput {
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

#[derive(Debug, Serialize)]
pub struct BookListItem {
    pub id: String,
    pub title: String,
    pub author: String,
    pub cover_image: Option<String>,
    pub category_name: Option<String>,
    pub status: String,
    pub is_digital: bool,
    pub views_count: i32,
}

impl Book {
    pub async fn list(
        pool: &DbPool,
        search: Option<&str>,
        category: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<Self>> {
        let mut query = String::from(
            r#"SELECT b.*, c.name as category_name, c.slug as category_slug
               FROM books b
               LEFT JOIN categories c ON b.category_id = c.id
               WHERE 1=1"#,
        );
        let mut params: Vec<String> = vec![];

        if let Some(s) = search {
            query.push_str(" AND (b.title LIKE ? OR b.author LIKE ? OR b.isbn LIKE ?)");
            params.push(format!("%{}%", s));
            params.push(format!("%{}%", s));
            params.push(format!("%{}%", s));
        }
        if let Some(cat) = category {
            query.push_str(" AND c.slug = ?");
            params.push(cat.to_string());
        }

        query.push_str(" ORDER BY b.views_count DESC, b.created_at DESC LIMIT ? OFFSET ?");
        params.push(limit.to_string());
        params.push(offset.to_string());

        let mut qb = sqlx::query_as::<_, Self>(&query);
        for p in params {
            qb = qb.bind(p);
        }
        let books = qb.fetch_all(pool).await?;
        Ok(books)
    }

    pub async fn count(
        pool: &DbPool,
        search: Option<&str>,
        category: Option<&str>,
    ) -> AppResult<i64> {
        let mut query = String::from(
            r#"SELECT COUNT(*) as cnt FROM books b
               LEFT JOIN categories c ON b.category_id = c.id
               WHERE 1=1"#,
        );
        if let Some(s) = search {
            query = format!("{} AND (b.title LIKE ? OR b.author LIKE ? OR b.isbn LIKE ?)", query);
        }
        if let Some(cat) = category {
            query = format!("{} AND c.slug = ?", query);
        }
        let mut qb = sqlx::query_as::<_, (i64,)>(&query);
        if let Some(s) = search {
            qb = qb.bind(format!("%{}%", s)).bind(format!("%{}%", s)).bind(format!("%{}%", s));
        }
        if let Some(cat) = category {
            qb = qb.bind(cat);
        }
        let (count,) = qb.fetch_one(pool).await?;
        Ok(count)
    }

    pub async fn find_by_id(pool: &DbPool, id: &str) -> AppResult<Option<Self>> {
        let book = sqlx::query_as::<_, Self>(
            r#"SELECT b.*, c.name as category_name, c.slug as category_slug
               FROM books b
               LEFT JOIN categories c ON b.category_id = c.id
               WHERE b.id = ?1"#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;
        Ok(book)
    }

    pub async fn increment_views(pool: &DbPool, id: &str) -> AppResult<()> {
        sqlx::query("UPDATE books SET views_count = views_count + 1 WHERE id = ?1")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn create(pool: &DbPool, input: &NewBookInput, cover: Option<&str>, file: Option<&str>) -> AppResult<Self> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        let available = if input.is_digital { input.total_copies } else { input.total_copies };

        sqlx::query(
            r#"INSERT INTO books (id, category_id, title, author, publisher, isbn, publication_year,
               total_copies, available_copies, cover_image, file_path, synopsis, is_digital, status, views_count, created_at, updated_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'available', 0, ?14, ?15)"#,
        )
        .bind(&id)
        .bind(&input.category_id)
        .bind(&input.title)
        .bind(&input.author)
        .bind(&input.publisher)
        .bind(&input.isbn)
        .bind(&input.publication_year)
        .bind(input.total_copies)
        .bind(available)
        .bind(cover)
        .bind(file)
        .bind(&input.synopsis)
        .bind(input.is_digital)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await?;

        Ok(Self::find_by_id(pool, &id).await?.unwrap())
    }

    pub async fn update(
        pool: &DbPool,
        id: &str,
        input: &NewBookInput,
        cover: Option<&str>,
        file: Option<&str>,
    ) -> AppResult<Self> {
        sqlx::query(
            r#"UPDATE books SET category_id = ?1, title = ?2, author = ?3, publisher = ?4,
               isbn = ?5, publication_year = ?6, total_copies = ?7,
               cover_image = COALESCE(?8, cover_image), file_path = COALESCE(?9, file_path),
               synopsis = ?10, is_digital = ?11, updated_at = ?12
               WHERE id = ?13"#,
        )
        .bind(&input.category_id)
        .bind(&input.title)
        .bind(&input.author)
        .bind(&input.publisher)
        .bind(&input.isbn)
        .bind(&input.publication_year)
        .bind(input.total_copies)
        .bind(cover)
        .bind(file)
        .bind(&input.synopsis)
        .bind(input.is_digital)
        .bind(chrono::Utc::now().naive_utc())
        .bind(id)
        .execute(pool)
        .await?;

        Ok(Self::find_by_id(pool, id).await?.unwrap())
    }

    pub async fn delete(pool: &DbPool, id: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM books WHERE id = ?1")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }
}
