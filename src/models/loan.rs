use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Loan {
    pub id: String,
    pub book_id: String,
    pub user_id: String,
    pub loan_date: NaiveDateTime,
    pub due_date: NaiveDateTime,
    pub return_date: Option<NaiveDateTime>,
    pub fine_amount: i64,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub book_title: Option<String>,
    pub user_email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NewLoanInput {
    pub book_id: String,
}

impl Loan {
    pub async fn create(pool: &DbPool, user_id: &str, input: &NewLoanInput) -> AppResult<Self> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        let due_date = now + chrono::Duration::days(7);

        sqlx::query(
            r#"INSERT INTO loans (id, book_id, user_id, loan_date, due_date, return_date, fine_amount, status, created_at)
               VALUES (?1, ?2, ?3, ?4, ?5, NULL, 0, 'active', ?6)"#,
        )
        .bind(&id)
        .bind(&input.book_id)
        .bind(user_id)
        .bind(now)
        .bind(due_date)
        .bind(now)
        .execute(pool)
        .await?;

        sqlx::query("UPDATE books SET available_copies = available_copies - 1 WHERE id = ?1 AND available_copies > 0")
            .bind(&input.book_id)
            .execute(pool)
            .await?;

        let loan = sqlx::query_as::<_, Self>(
            r#"SELECT l.*, b.title as book_title, u.email as user_email
               FROM loans l
               JOIN books b ON l.book_id = b.id
               JOIN users u ON l.user_id = u.id
               WHERE l.id = ?1"#,
        )
        .bind(&id)
        .fetch_one(pool)
        .await?;

        Ok(loan)
    }

    pub async fn list_active(pool: &DbPool) -> AppResult<Vec<Self>> {
        let loans = sqlx::query_as::<_, Self>(
            r#"SELECT l.*, b.title as book_title, u.email as user_email
               FROM loans l
               JOIN books b ON l.book_id = b.id
               JOIN users u ON l.user_id = u.id
               WHERE l.status = 'active'
               ORDER BY l.due_date ASC"#,
        )
        .fetch_all(pool)
        .await?;
        Ok(loans)
    }

    pub async fn list_by_user(pool: &DbPool, user_id: &str) -> AppResult<Vec<Self>> {
        let loans = sqlx::query_as::<_, Self>(
            r#"SELECT l.*, b.title as book_title, u.email as user_email
               FROM loans l
               JOIN books b ON l.book_id = b.id
               JOIN users u ON l.user_id = u.id
               WHERE l.user_id = ?1
               ORDER BY l.loan_date DESC"#,
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;
        Ok(loans)
    }

    pub async fn return_book(pool: &DbPool, loan_id: &str) -> AppResult<Self> {
        let loan = sqlx::query_as::<_, Self>(
            "SELECT * FROM loans WHERE id = ?1"
        )
        .bind(loan_id)
        .fetch_one(pool)
        .await?;

        let now = chrono::Utc::now().naive_utc();
        let mut fine_amount: i64 = 0;

        if now > loan.due_date {
            let overdue_days = (now - loan.due_date).num_days();
            fine_amount = overdue_days * 5000;
        }

        sqlx::query(
            r#"UPDATE loans SET return_date = ?1, fine_amount = ?2, status = 'returned' WHERE id = ?3"#,
        )
        .bind(now)
        .bind(fine_amount)
        .bind(loan_id)
        .execute(pool)
        .await?;

        sqlx::query("UPDATE books SET available_copies = available_copies + 1 WHERE id = ?1")
            .bind(&loan.book_id)
            .execute(pool)
            .await?;

        let updated = sqlx::query_as::<_, Self>(
            r#"SELECT l.*, b.title as book_title, u.email as user_email
               FROM loans l
               JOIN books b ON l.book_id = b.id
               JOIN users u ON l.user_id = u.id
               WHERE l.id = ?1"#,
        )
        .bind(loan_id)
        .fetch_one(pool)
        .await?;

        Ok(updated)
    }
}
