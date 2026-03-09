use tauri::State;

use crate::database::repository::policy_repository;
use crate::database::Database;
use crate::error::AppError;
use crate::models::policy::Policy;

#[tauri::command]
pub async fn list_policies(
    db: State<'_, Database>,
) -> Result<Vec<Policy>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    policy_repository::list_policies(&conn).map_err(|e: AppError| e.to_string())
}

#[tauri::command]
pub async fn get_policy(
    db: State<'_, Database>,
    policy_id: String,
) -> Result<Policy, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    policy_repository::get_policy(&conn, &policy_id).map_err(|e: AppError| e.to_string())
}
