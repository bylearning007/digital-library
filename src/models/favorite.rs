use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Favorite {
    pub id: String,
    pub user_id: String,
    pub book_id: String,
    pub created_at: NaiveDateTime,
}

impl Favorite {
    pub async fn toggle(pool: &DbPool, user_id: &str, book_id: &str) -> AppResult<bool> {
        let exists = sqlx::query_as::<_, Favorite>(
            "SELECT * FROM favorites WHERE user_id = ?1 AND book_id = ?2"
        )
        .bind(user_id)
        .bind(book_id)
        .fetch_optional(pool)
        .await?;

        match exists {
            Some(_) => {
                sqlx::query("DELETE FROM favorites WHERE user_id = ?1 AND book_id = ?2")
                    .bind(user_id)
                    .bind(book_id)
                    .execute(pool)
                    .await?;
                Ok(false)
            }
            None => {
                let id = uuid::Uuid::new_v4().to_string();
                let now = chrono::Utc::now().naive_utc();
                sqlx::query(
                    "INSERT INTO favorites (id, user_id, book_id, created_at) VALUES (?1, ?2, ?3, ?4)"
                )
                .bind(&id)
                .bind(user_id)
                .bind(book_id)
                .bind(now)
                .execute(pool)
                .await?;
                Ok(true)
            }
        }
    }

    pub async fn is_favorited(pool: &DbPool, user_id: &str, book_id: &str) -> AppResult<bool> {
        let exists = sqlx::query_as::<_, Favorite>(
            "SELECT * FROM favorites WHERE user_id = ?1 AND book_id = ?2"
        )
        .bind(user_id)
        .bind(book_id)
        .fetch_optional(pool)
        .await?;
        Ok(exists.is_some())
    }

    pub async fn list_by_user(pool: &DbPool, user_id: &str) -> AppResult<Vec<Self>> {
        let favs = sqlx::query_as::<_, Self>(
            "SELECT * FROM favorites WHERE user_id = ?1 ORDER BY created_at DESC"
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;
        Ok(favs)
    }
}
