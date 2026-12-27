use std::path::Path;
use crate::errors::AppResult;

pub fn ensure_dir(path: &Path) -> AppResult<()> {
    if !path.exists() {
        std::fs::create_dir_all(path).map_err(|e| {
            crate::errors::AppError::Internal(format!("Gagal buat direktori: {}", e))
        })?;
    }
    Ok(())
}

pub fn sanitize_filename(filename: &str) -> String {
    filename.replace('/', "_").replace('\\', "_").replace(' ', "_")
}
