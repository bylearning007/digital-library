use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
}

impl Category {
    pub async fn list(pool: &DbPool) -> AppResult<Vec<Self>> {
        let cats = sqlx::query_as::<_, Category>("SELECT * FROM categories ORDER BY name ASC")
            .fetch_all(pool)
            .await?;
        Ok(cats)
    }

    pub async fn find_by_slug(pool: &DbPool, slug: &str) -> AppResult<Option<Self>> {
        let cat = sqlx::query_as::<_, Category>("SELECT * FROM categories WHERE slug = ?1")
            .bind(slug)
            .fetch_optional(pool)
            .await?;
        Ok(cat)
    }

    pub async fn create(pool: &DbPool, name: &str, slug: &str, description: Option<&str>) -> AppResult<Self> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        sqlx::query(
            "INSERT INTO categories (id, name, slug, description, created_at) VALUES (?1, ?2, ?3, ?4, ?5)"
        )
        .bind(&id)
        .bind(name)
        .bind(slug)
        .bind(description)
        .bind(now)
        .execute(pool)
        .await?;

        Ok(Self::find_by_slug(pool, slug).await?.unwrap())
    }
}
