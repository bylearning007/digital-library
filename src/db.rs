use std::str::FromStr;
use sqlx::{sqlite::{SqliteConnectOptions, SqlitePool}, Pool, Sqlite};
use crate::config::Config;
use tracing::info;

pub type DbPool = Pool<Sqlite>;

pub async fn connect(config: &Config) -> Result<DbPool, sqlx::Error> {
    info!("🔌 Menghubungkan ke database: {}", config.database_url);
    let options = if config.database_url.starts_with("sqlite:") {
        SqliteConnectOptions::from_str(&config.database_url)
            .map_err(|e| sqlx::Error::Configuration(e.into()))?
            .create_if_missing(true)
            .foreign_keys(true)
    } else {
        // Non-SQLite URLs are used as-is (future PostgreSQL support).
        SqliteConnectOptions::from_str(&config.database_url)
            .map_err(|e| sqlx::Error::Configuration(e.into()))?
    };
    let pool = SqlitePool::connect_with(options).await?;
    info!("✅ Database terkoneksi");
    Ok(pool)
}

pub async fn run_migrations(pool: &DbPool) -> Result<(), sqlx::Error> {
    info!("📦 Menjalankan migrasi database...");
    sqlx::migrate!("./migrations").run(pool).await?;
    info!("✅ Migrasi selesai");
    Ok(())
}
