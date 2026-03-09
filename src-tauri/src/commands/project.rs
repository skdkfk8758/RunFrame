use tauri::State;

use crate::database::repository::project_repository;
use crate::database::Database;
use crate::error::AppError;
use crate::models::project::Project;

#[tauri::command]
pub async fn open_project(
    db: State<'_, Database>,
    path: String,
) -> Result<Project, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();

    // 기존 프로젝트가 있으면 last_opened_at만 업데이트, 없으면 새로 생성
    if let Ok(mut existing) = project_repository::find_by_path(&conn, &path) {
        existing.last_opened_at = now;
        project_repository::upsert_project(&conn, &existing).map_err(|e: AppError| e.to_string())?;
        return Ok(existing);
    }

    let name = std::path::Path::new(&path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Untitled")
        .to_string();
    let project = Project {
        project_id: uuid::Uuid::new_v4().to_string(),
        name,
        path,
        last_opened_at: now,
    };
    project_repository::upsert_project(&conn, &project).map_err(|e: AppError| e.to_string())?;
    Ok(project)
}

#[tauri::command]
pub async fn list_recent_projects(
    db: State<'_, Database>,
) -> Result<Vec<Project>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    project_repository::list_recent_projects(&conn).map_err(|e: AppError| e.to_string())
}
