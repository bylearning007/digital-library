use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ReadingProgress {
    pub id: String,
    pub user_id: String,
    pub book_id: String,
    pub page: i32,
    pub percent: f64,
    pub last_read_at: NaiveDateTime,
}

impl ReadingProgress {
    pub async fn upsert(pool: &DbPool, user_id: &str, book_id: &str, page: i32, percent: f64) -> AppResult<Self> {
        let now = chrono::Utc::now().naive_utc();

        let updated = sqlx::query(
            r#"UPDATE reading_progress SET page = ?1, percent = ?2, last_read_at = ?3
               WHERE user_id = ?4 AND book_id = ?5"#,
        )
        .bind(page)
        .bind(percent)
        .bind(now)
        .bind(user_id)
        .bind(book_id)
        .execute(pool)
        .await?;

        if updated.rows_affected() > 0 {
            let prog = sqlx::query_as::<_, Self>(
                "SELECT * FROM reading_progress WHERE user_id = ?1 AND book_id = ?2"
            )
            .bind(user_id)
            .bind(book_id)
            .fetch_one(pool)
            .await?;
            return Ok(prog);
        }

        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            r#"INSERT INTO reading_progress (id, user_id, book_id, page, percent, last_read_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6)"#,
        )
        .bind(&id)
        .bind(user_id)
        .bind(book_id)
        .bind(page)
        .bind(percent)
        .bind(now)
        .execute(pool)
        .await?;

        let prog = sqlx::query_as::<_, Self>(
            "SELECT * FROM reading_progress WHERE id = ?1"
        )
        .bind(&id)
        .fetch_one(pool)
        .await?;
        Ok(prog)
    }

    pub async fn get(pool: &DbPool, user_id: &str, book_id: &str) -> AppResult<Option<Self>> {
        let prog = sqlx::query_as::<_, Self>(
            "SELECT * FROM reading_progress WHERE user_id = ?1 AND book_id = ?2"
        )
        .bind(user_id)
        .bind(book_id)
        .fetch_optional(pool)
        .await?;
        Ok(prog)
    }

    pub async fn list_by_user(pool: &DbPool, user_id: &str) -> AppResult<Vec<Self>> {
        let progs = sqlx::query_as::<_, Self>(
            "SELECT * FROM reading_progress WHERE user_id = ?1 ORDER BY last_read_at DESC"
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;
        Ok(progs)
    }
}
