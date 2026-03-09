use tauri::State;

use crate::database::repository::{approval_repository, step_repository};
use crate::database::Database;
use crate::error::AppError;
use crate::models::approval::{ApprovalAction, ApprovalRecord, ApprovalTrigger};
use crate::models::step::{Step, StepStatus};
use crate::services::process_manager::PendingApprovals;

#[tauri::command]
pub async fn list_steps(
    db: State<'_, Database>,
    task_id: String,
) -> Result<Vec<Step>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    step_repository::list_steps_by_task(&conn, &task_id).map_err(|e: AppError| e.to_string())
}

#[tauri::command]
pub async fn get_step(
    db: State<'_, Database>,
    step_id: String,
) -> Result<Step, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    step_repository::get_step(&conn, &step_id).map_err(|e: AppError| e.to_string())
}

#[tauri::command]
pub async fn approve_step(
    db: State<'_, Database>,
    pending: State<'_, PendingApprovals>,
    step_id: String,
    comment: Option<String>,
) -> Result<ApprovalRecord, String> {
    let record = {
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        // Verify step exists
        let _step = step_repository::get_step(&conn, &step_id).map_err(|e: AppError| e.to_string())?;
        let now = chrono::Utc::now().to_rfc3339();
        let record = ApprovalRecord {
            approval_id: uuid::Uuid::new_v4().to_string(),
            step_id: step_id.clone(),
            trigger: ApprovalTrigger::PlanComplete,
            action: ApprovalAction::Approve,
            comment,
            created_at: now,
        };
        approval_repository::insert_approval(&conn, &record).map_err(|e: AppError| e.to_string())?;
        // Update step status to Done after approval
        step_repository::update_step_status(&conn, &step_id, StepStatus::Done)
            .map_err(|e: AppError| e.to_string())?;
        record
    }; // conn guard dropped here

    // Wake up TaskRunner if it's waiting on this step
    if let Ok(map) = pending.lock() {
        if let Some(notify) = map.get(&step_id) {
            notify.notify_one();
        }
    }
    Ok(record)
}

#[tauri::command]
pub async fn reject_step(
    db: State<'_, Database>,
    pending: State<'_, PendingApprovals>,
    step_id: String,
    comment: Option<String>,
) -> Result<ApprovalRecord, String> {
    let record = {
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        let _step = step_repository::get_step(&conn, &step_id).map_err(|e: AppError| e.to_string())?;
        let now = chrono::Utc::now().to_rfc3339();
        let record = ApprovalRecord {
            approval_id: uuid::Uuid::new_v4().to_string(),
            step_id: step_id.clone(),
            trigger: ApprovalTrigger::PlanComplete,
            action: ApprovalAction::Reject,
            comment,
            created_at: now,
        };
        approval_repository::insert_approval(&conn, &record).map_err(|e: AppError| e.to_string())?;
        // Update step status to Failed after rejection
        step_repository::update_step_status(&conn, &step_id, StepStatus::Failed)
            .map_err(|e: AppError| e.to_string())?;
        record
    }; // conn guard dropped here

    // Wake up TaskRunner so it can detect the rejection
    if let Ok(map) = pending.lock() {
        if let Some(notify) = map.get(&step_id) {
            notify.notify_one();
        }
    }
    Ok(record)
}

#[tauri::command]
pub async fn retry_step(
    db: State<'_, Database>,
    step_id: String,
) -> Result<Step, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    // Reset step status to Pending for retry
    step_repository::update_step_status(&conn, &step_id, StepStatus::Pending)
        .map_err(|e: AppError| e.to_string())?;
    step_repository::get_step(&conn, &step_id).map_err(|e: AppError| e.to_string())
}
