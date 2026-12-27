use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{NaiveDateTime, Utc};
use validator::Validate;
use crate::errors::AppResult;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub role: String, // member, librarian, admin
    pub is_active: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterInput {
    #[validate(email(message = "Email tidak valid"))]
    pub email: String,
    #[validate(length(min = 6, message = "Password minimal 6 karakter"))]
    pub password: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct UserProfile {
    pub id: String,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub role: String,
    pub created_at: NaiveDateTime,
}

impl User {
    pub async fn find_by_email(pool: &DbPool, email: &str) -> AppResult<Option<Self>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE email = ?1"
        )
        .bind(email)
        .fetch_optional(pool)
        .await?;
        Ok(user)
    }

    pub async fn find_by_id(pool: &DbPool, id: &str) -> AppResult<Option<Self>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = ?1"
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;
        Ok(user)
    }

    pub async fn create(pool: &DbPool, input: &RegisterInput, password_hash: &str) -> AppResult<Self> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now().naive_utc();
        sqlx::query(
            r#"INSERT INTO users (id, email, password_hash, full_name, phone, address, role, is_active, created_at, updated_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'member', 1, ?7, ?8)"#,
        )
        .bind(&id)
        .bind(&input.email)
        .bind(password_hash)
        .bind(&input.full_name)
        .bind(&input.phone)
        .bind(&input.address)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await?;

        Ok(Self::find_by_id(pool, &id).await?.unwrap())
    }

    pub async fn verify_password(pool: &DbPool, email: &str, password: &str) -> AppResult<Option<Self>> {
        if let Some(user) = Self::find_by_email(pool, email).await? {
            if bcrypt::verify(password, &user.password_hash).unwrap_or(false) {
                return Ok(Some(user));
            }
        }
        Ok(None)
    }

    pub fn to_profile(&self) -> UserProfile {
        UserProfile {
            id: self.id.clone(),
            email: self.email.clone(),
            full_name: self.full_name.clone(),
            phone: self.phone.clone(),
            address: self.address.clone(),
            role: self.role.clone(),
            created_at: self.created_at,
        }
    }
}
