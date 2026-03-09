use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::task::{Task, TaskRepository, TaskStatus};

pub struct SqliteTaskRepository;

impl SqliteTaskRepository {
    fn row_to_task(row: &rusqlite::Row) -> rusqlite::Result<Task> {
        Ok(Task {
            task_id: row.get("task_id")?,
            project_id: row.get("project_id")?,
            title: row.get("title")?,
            objective: row.get("objective")?,
            selected_policy: row.get("selected_policy")?,
            provider_binding: row.get("provider_binding")?,
            status: parse_task_status(&row.get::<_, String>("status")?),
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }
}

impl TaskRepository for SqliteTaskRepository {
    fn insert(&self, task: &Task) -> Result<(), Box<dyn std::error::Error>> {
        // This method requires a connection; we use a helper pattern.
        // In practice, callers use the free functions below.
        Err("Use insert_task() free function with connection".into())
    }

    fn list_by_project(&self, _project_id: &str) -> Result<Vec<Task>, Box<dyn std::error::Error>> {
        Err("Use list_tasks_by_project() free function with connection".into())
    }

    fn get(&self, _task_id: &str) -> Result<Option<Task>, Box<dyn std::error::Error>> {
        Err("Use get_task() free function with connection".into())
    }

    fn update_status(
        &self,
        _task_id: &str,
        _status: TaskStatus,
    ) -> Result<(), Box<dyn std::error::Error>> {
        Err("Use update_task_status() free function with connection".into())
    }
}

// --- Free functions that accept &Connection ---

pub fn insert_task(conn: &Connection, task: &Task) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO tasks (task_id, project_id, title, objective, selected_policy, provider_binding, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            task.task_id,
            task.project_id,
            task.title,
            task.objective,
            task.selected_policy,
            task.provider_binding,
            task_status_to_str(&task.status),
            task.created_at,
            task.updated_at,
        ],
    )?;
    Ok(())
}

pub fn list_tasks_by_project(
    conn: &Connection,
    project_id: &str,
) -> Result<Vec<Task>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT task_id, project_id, title, objective, selected_policy, provider_binding, status, created_at, updated_at
         FROM tasks WHERE project_id = ?1 ORDER BY created_at DESC",
    )?;
    let tasks = stmt
        .query_map(params![project_id], SqliteTaskRepository::row_to_task)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tasks)
}

pub fn get_task(conn: &Connection, task_id: &str) -> Result<Task, AppError> {
    conn.query_row(
        "SELECT task_id, project_id, title, objective, selected_policy, provider_binding, status, created_at, updated_at
         FROM tasks WHERE task_id = ?1",
        params![task_id],
        SqliteTaskRepository::row_to_task,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Task not found: {}", task_id))
        }
        other => AppError::Database(other),
    })
}

pub fn update_task_status(
    conn: &Connection,
    task_id: &str,
    status: TaskStatus,
) -> Result<(), AppError> {
    let rows = conn.execute(
        "UPDATE tasks SET status = ?1, updated_at = datetime('now') WHERE task_id = ?2",
        params![task_status_to_str(&status), task_id],
    )?;
    if rows == 0 {
        return Err(AppError::NotFound(format!("Task not found: {}", task_id)));
    }
    Ok(())
}

fn task_status_to_str(status: &TaskStatus) -> &'static str {
    match status {
        TaskStatus::Draft => "draft",
        TaskStatus::Queued => "queued",
        TaskStatus::Running => "running",
        TaskStatus::Blocked => "blocked",
        TaskStatus::Done => "done",
        TaskStatus::Failed => "failed",
        TaskStatus::Cancelled => "cancelled",
    }
}

fn parse_task_status(s: &str) -> TaskStatus {
    match s {
        "draft" => TaskStatus::Draft,
        "queued" => TaskStatus::Queued,
        "running" => TaskStatus::Running,
        "blocked" => TaskStatus::Blocked,
        "done" => TaskStatus::Done,
        "failed" => TaskStatus::Failed,
        "cancelled" => TaskStatus::Cancelled,
        _ => TaskStatus::Draft,
    }
}
