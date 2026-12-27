use axum::{
    extract::{State, Form, Json},
    response::Json as AxumJson,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use crate::{state::AppState, errors::AppResult};
use crate::models::user::{RegisterInput, LoginInput, User};
use bcrypt::hash;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    pub user: Option<serde_json::Value>,
    pub token: Option<String>,
}

// POST /api/auth/register
pub async fn register(
    State(state): State<AppState>,
    AxumJson(input): AxumJson<RegisterRequest>,
) -> AppResult<AxumJson<serde_json::Value>> {
    if User::find_by_email(&state.db, &input.email).await?.is_some() {
        return Ok(AxumJson(json!({
            "success": false,
            "message": "Email sudah terdaftar",
            "user": None::<String>,
            "token": None::<String>
        })));
    }

    let password_hash = hash(&input.password, state.config.bcrypt_cost).map_err(|e| {
        crate::errors::AppError::Internal(format!("Gagal hash password: {}", e))
    })?;

    let input = RegisterInput {
        email: input.email,
        password: input.password,
        full_name: input.full_name,
        phone: input.phone,
        address: input.address,
    };

    let user = User::create(&state.db, &input, &password_hash).await?;

    Ok(AxumJson(json!({
        "success": true,
        "message": "Pendaftaran berhasil",
        "user": {
            "id": user.id.to_string(),
            "email": user.email,
            "full_name": user.full_name,
            "role": user.role,
        },
        "token": format!("session_{}", user.id)
    })))
}

// POST /api/auth/login
pub async fn login(
    State(state): State<AppState>,
    AxumJson(input): AxumJson<LoginRequest>,
) -> AppResult<AxumJson<serde_json::Value>> {
    match User::verify_password(&state.db, &input.email, &input.password).await? {
        Some(user) => {
            // Generate simple token (in production use JWT)
            let token = format!("session_{}", user.id);

            Ok(AxumJson(json!({
                "success": true,
                "message": "Login berhasil",
                "user": {
                    "id": user.id.to_string(),
                    "email": user.email,
                    "full_name": user.full_name,
                    "role": user.role,
                },
                "token": token
            })))
        }
        None => {
            Ok(AxumJson(json!({
                "success": false,
                "message": "Email atau password salah",
                "user": None::<String>,
                "token": None::<String>
            })))
        }
    }
}
