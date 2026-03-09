use tauri::State;

use crate::database::repository::provider_repository;
use crate::database::Database;
use crate::error::AppError;
use crate::models::provider::Provider;

#[tauri::command]
pub async fn list_providers(
    db: State<'_, Database>,
) -> Result<Vec<Provider>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    provider_repository::list_providers(&conn).map_err(|e: AppError| e.to_string())
}

#[tauri::command]
pub async fn get_provider_status(
    db: State<'_, Database>,
    provider_id: String,
) -> Result<Provider, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    provider_repository::get_provider(&conn, &provider_id).map_err(|e: AppError| e.to_string())
}
