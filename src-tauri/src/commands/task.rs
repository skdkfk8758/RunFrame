use tauri::State;

use crate::database::repository::{step_repository, task_repository};
use crate::database::Database;
use crate::error::AppError;
use crate::models::task::{Task, TaskStatus};

#[tauri::command]
pub async fn create_task(
    db: State<'_, Database>,
    project_id: String,
    title: String,
    objective: Option<String>,
    policy_id: String,
) -> Result<Task, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    let task = Task {
        task_id: uuid::Uuid::new_v4().to_string(),
        project_id,
        title,
        objective,
        selected_policy: policy_id,
        provider_binding: None,
        status: TaskStatus::Draft,
        created_at: now.clone(),
        updated_at: now,
    };
    task_repository::insert_task(&conn, &task).map_err(|e: AppError| e.to_string())?;
    Ok(task)
}

#[tauri::command]
pub async fn list_tasks(
    db: State<'_, Database>,
    project_id: String,
) -> Result<Vec<Task>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    task_repository::list_tasks_by_project(&conn, &project_id).map_err(|e: AppError| e.to_string())
}

#[tauri::command]
pub async fn get_task(
    db: State<'_, Database>,
    task_id: String,
) -> Result<Task, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    task_repository::get_task(&conn, &task_id).map_err(|e: AppError| e.to_string())
}

#[tauri::command]
pub async fn run_task(
    db: State<'_, Database>,
    task_id: String,
) -> Result<Task, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    // Stub: just update status to Queued
    task_repository::update_task_status(&conn, &task_id, TaskStatus::Queued)
        .map_err(|e: AppError| e.to_string())?;
    task_repository::get_task(&conn, &task_id).map_err(|e: AppError| e.to_string())
}

#[tauri::command]
pub async fn cancel_task(
    db: State<'_, Database>,
    task_id: String,
) -> Result<Task, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut task = task_repository::get_task(&conn, &task_id)
        .map_err(|e: AppError| e.to_string())?;
    let mut steps = step_repository::list_steps_by_task(&conn, &task_id)
        .map_err(|e: AppError| e.to_string())?;

    // Aggregate Root: Task::cancel()이 Task + 하위 Step 상태를 일괄 전환
    task.cancel(&mut steps);

    task_repository::update_task_status(&conn, &task_id, TaskStatus::Cancelled)
        .map_err(|e: AppError| e.to_string())?;
    for step in &steps {
        step_repository::update_step_status(&conn, &step.step_id, step.status.clone())
            .map_err(|e: AppError| e.to_string())?;
    }
    Ok(task)
}
