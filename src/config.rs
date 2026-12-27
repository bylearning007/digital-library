use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub app_port: u16,
    pub app_host: String,
    pub session_secret: String,
    pub bcrypt_cost: u32,
    pub app_name: String,
    pub app_base_url: String,
    pub donation_enabled: bool,
    pub donation_paypal_url: Option<String>,
    pub donation_saweria_url: Option<String>,
    pub donation_trakteer_url: Option<String>,
    pub donation_bank_name: Option<String>,
    pub donation_bank_account: Option<String>,
    pub donation_bank_holder: Option<String>,
    
    // Google Drive Integration
    pub google_drive_enabled: bool,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub google_redirect_uri: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        // Load a local `.env` file when present; real environment variables win.
        let _ = dotenvy::dotenv();
        Ok(Self {
            database_url: env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:database.sqlite".to_string()),
            app_port: env::var("APP_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .unwrap_or(3000),
            app_host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            session_secret: env::var("SESSION_SECRET")
                .unwrap_or_else(|_| "dev-secret-change-me-in-production".to_string()),
            bcrypt_cost: env::var("BCRYPT_COST")
                .unwrap_or_else(|_| "12".to_string())
                .parse()
                .unwrap_or(12),
            app_name: env::var("APP_NAME").unwrap_or_else(|_| "Perpustakaan Digital Nusantara".to_string()),
            app_base_url: env::var("APP_BASE_URL").unwrap_or_else(|_| "http://localhost:3000".to_string()),
            donation_enabled: env::var("DONATION_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse::<bool>()
                .unwrap_or(true),
            donation_paypal_url: env::var("DONATION_PAYPAL_URL").ok(),
            donation_saweria_url: env::var("DONATION_SAWERIA_URL").ok(),
            donation_trakteer_url: env::var("DONATION_TRAKTEER_URL").ok(),
            donation_bank_name: env::var("DONATION_BANK_NAME").ok(),
            donation_bank_account: env::var("DONATION_BANK_ACCOUNT").ok(),
            donation_bank_holder: env::var("DONATION_BANK_HOLDER").ok(),
            google_drive_enabled: env::var("GOOGLE_DRIVEN_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .parse::<bool>()
                .unwrap_or(false),
            google_client_id: env::var("GOOGLE_CLIENT_ID").ok(),
            google_client_secret: env::var("GOOGLE_CLIENT_SECRET").ok(),
            google_redirect_uri: env::var("GOOGLE_REDIRECT_URI").ok(),
        })
    }
}
