use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Reservation {
    pub id: String,
    pub book_id: String,
    pub user_id: String,
    pub reserved_at: NaiveDateTime,
    pub pickup_until: Option<NaiveDateTime>,
    pub status: String,
    pub created_at: NaiveDateTime,
}

impl Reservation {
    pub async fn create(pool: &DbPool, user_id: &str, book_id: &str) -> AppResult<Self> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        let pickup_until = now + chrono::Duration::days(3);

        sqlx::query(
            r#"INSERT INTO reservations (id, book_id, user_id, reserved_at, pickup_until, status, created_at)
               VALUES (?1, ?2, ?3, ?4, ?5, 'active', ?6)"#,
        )
        .bind(&id)
        .bind(book_id)
        .bind(user_id)
        .bind(now)
        .bind(pickup_until)
        .bind(now)
        .execute(pool)
        .await?;

        let res = sqlx::query_as::<_, Self>("SELECT * FROM reservations WHERE id = ?1")
            .bind(&id)
            .fetch_one(pool)
            .await?;
        Ok(res)
    }

    pub async fn list_by_user(pool: &DbPool, user_id: &str) -> AppResult<Vec<Self>> {
        let res = sqlx::query_as::<_, Self>(
            "SELECT * FROM reservations WHERE user_id = ?1 ORDER BY reserved_at DESC"
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;
        Ok(res)
    }
}
