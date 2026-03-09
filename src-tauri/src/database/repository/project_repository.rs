use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::project::Project;

pub struct SqliteProjectRepository;

impl SqliteProjectRepository {
    fn row_to_project(row: &rusqlite::Row) -> rusqlite::Result<Project> {
        Ok(Project {
            project_id: row.get("project_id")?,
            name: row.get("name")?,
            path: row.get("path")?,
            last_opened_at: row.get("last_opened_at")?,
        })
    }
}

pub fn upsert_project(conn: &Connection, project: &Project) -> Result<(), AppError> {
    conn.execute(
        "INSERT OR REPLACE INTO projects (project_id, name, path, last_opened_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            project.project_id,
            project.name,
            project.path,
            project.last_opened_at,
        ],
    )?;
    Ok(())
}

pub fn list_recent_projects(conn: &Connection) -> Result<Vec<Project>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT project_id, name, path, last_opened_at
         FROM projects ORDER BY last_opened_at DESC",
    )?;
    let projects = stmt
        .query_map([], SqliteProjectRepository::row_to_project)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(projects)
}

pub fn find_by_path(conn: &Connection, path: &str) -> Result<Project, AppError> {
    conn.query_row(
        "SELECT project_id, name, path, last_opened_at
         FROM projects WHERE path = ?1",
        params![path],
        SqliteProjectRepository::row_to_project,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Project not found for path: {}", path))
        }
        other => AppError::Database(other),
    })
}

pub fn get_project(conn: &Connection, project_id: &str) -> Result<Project, AppError> {
    conn.query_row(
        "SELECT project_id, name, path, last_opened_at
         FROM projects WHERE project_id = ?1",
        params![project_id],
        SqliteProjectRepository::row_to_project,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Project not found: {}", project_id))
        }
        other => AppError::Database(other),
    })
}
