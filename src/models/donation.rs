use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Donation {
    pub id: String,
    pub donor_name: Option<String>,
    pub donor_email: Option<String>,
    pub amount: i64,
    pub currency: String,
    pub method: String,
    pub status: String,
    pub message: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct NewDonationInput {
    pub donor_name: Option<String>,
    pub donor_email: Option<String>,
    pub amount: i64,
    pub currency: Option<String>,
    pub method: String,
    pub message: Option<String>,
}

impl Donation {
    pub async fn create(pool: &DbPool, input: &NewDonationInput) -> AppResult<Self> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();

        sqlx::query(
            r#"INSERT INTO donations (id, donor_name, donor_email, amount, currency, method, status, message, created_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'pending', ?7, ?8)"#,
        )
        .bind(&id)
        .bind(&input.donor_name)
        .bind(&input.donor_email)
        .bind(input.amount)
        .bind(input.currency.as_deref().unwrap_or("IDR"))
        .bind(&input.method)
        .bind(&input.message)
        .bind(now)
        .execute(pool)
        .await?;

        let don = sqlx::query_as::<_, Self>("SELECT * FROM donations WHERE id = ?1")
            .bind(&id)
            .fetch_one(pool)
            .await?;
        Ok(don)
    }

    pub async fn list(pool: &DbPool, limit: i64, offset: i64) -> AppResult<Vec<Self>> {
        let dons = sqlx::query_as::<_, Self>(
            "SELECT * FROM donations WHERE status = 'completed' ORDER BY created_at DESC LIMIT ?1 OFFSET ?2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
        Ok(dons)
    }

    pub async fn list_all(pool: &DbPool, limit: i64, offset: i64) -> AppResult<Vec<Self>> {
        let dons = sqlx::query_as::<_, Self>(
            "SELECT * FROM donations ORDER BY created_at DESC LIMIT ?1 OFFSET ?2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
        Ok(dons)
    }

    pub async fn count_by_status(pool: &DbPool, status: &str) -> AppResult<i64> {
        let (count,) = sqlx::query_as::<_, (i64,)>(
            "SELECT COUNT(*) FROM donations WHERE status = ?1"
        )
        .bind(status)
        .fetch_one(pool)
        .await?;
        Ok(count)
    }

    /// Verify (completed) or reject (cancelled) a pending donation.
    /// Returns true only when a pending row was actually updated.
    pub async fn set_status(pool: &DbPool, id: &str, new_status: &str) -> AppResult<bool> {
        if !matches!(new_status, "completed" | "cancelled") {
            return Err(crate::errors::AppError::BadRequest(
                "Status donasi tidak valid".to_string(),
            ));
        }
        let result = sqlx::query(
            "UPDATE donations SET status = ?1 WHERE id = ?2 AND status = 'pending'"
        )
        .bind(new_status)
        .bind(id)
        .execute(pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn total_completed(pool: &DbPool) -> AppResult<i64> {
        let (total,) = sqlx::query_as::<_, (i64,)>(
            "SELECT COALESCE(SUM(amount), 0) FROM donations WHERE status = 'completed'"
        )
        .fetch_one(pool)
        .await?;
        Ok(total)
    }
}
