use tauri::Emitter;

use crate::database::repository::{step_repository, task_repository};
use crate::database::Database;
use crate::error::AppError;
use crate::models::step::{StepStatus, StepType};
use crate::models::task::TaskStatus;
use crate::providers;
use crate::services::approval::ApprovalService;
use crate::services::process_manager::{PendingApprovals, RunningProcesses};

#[derive(serde::Serialize, Clone)]
pub struct StepOutputEvent {
    pub step_id: String,
    pub stream: String,
    pub line: String,
}

#[derive(serde::Serialize, Clone)]
pub struct StepStatusEvent {
    pub step_id: String,
    pub task_id: String,
    pub status: String,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
}

pub struct TaskRunner;

impl TaskRunner {
    pub async fn run(app: tauri::AppHandle, task_id: String) -> Result<(), AppError> {
        use tauri::Manager;

        let db = app.state::<Database>();
        let processes = app.state::<RunningProcesses>().inner().clone();
        let conn = db.conn.clone();

        // Load task (validate it exists)
        let _task = {
            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
            task_repository::get_task(&conn, &task_id)?
        };

        // Set task to Running
        {
            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
            task_repository::update_task_status(&conn, &task_id, TaskStatus::Running)?;
        }
        let _ = app.emit("step:status", StepStatusEvent {
            step_id: String::new(),
            task_id: task_id.clone(),
            status: "running".to_string(),
            started_at: Some(chrono::Utc::now().to_rfc3339()),
            ended_at: None,
        });

        // Load steps
        let steps = {
            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
            step_repository::list_steps_by_task(&conn, &task_id)?
        };

        // Execute steps sequentially by order_index (already sorted by query)
        for step in &steps {
            // Set step to Running
            {
                let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                step_repository::update_step_status(&conn, &step.step_id, StepStatus::Running)?;
            }
            let _ = app.emit("step:status", StepStatusEvent {
                step_id: step.step_id.clone(),
                task_id: task_id.clone(),
                status: "running".to_string(),
                started_at: Some(chrono::Utc::now().to_rfc3339()),
                ended_at: None,
            });

            let result = if let Some(ref provider_name) = step.provider {
                // Resolve provider and execute
                let provider = providers::resolve_provider(provider_name).ok_or_else(|| {
                    AppError::InvalidOperation(format!(
                        "Unknown provider: {}",
                        provider_name
                    ))
                })?;

                if !provider.is_available() {
                    // Provider not available - fail step
                    let err = AppError::InvalidOperation(format!(
                        "Provider '{}' is not available",
                        provider_name
                    ));
                    {
                        let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                        step_repository::update_step_status(&conn, &step.step_id, StepStatus::Failed)?;
                        task_repository::update_task_status(&conn, &task_id, TaskStatus::Failed)?;
                    }
                    let _ = app.emit("step:status", StepStatusEvent {
                        step_id: step.step_id.clone(),
                        task_id: task_id.clone(),
                        status: "failed".to_string(),
                        started_at: None,
                        ended_at: Some(chrono::Utc::now().to_rfc3339()),
                    });
                    return Err(err);
                }

                match provider.execute_step(app.clone(), step, processes.clone()).await {
                    Ok(step_result) => Some(step_result),
                    Err(e) => {
                        // Step execution failed
                        {
                            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                            step_repository::update_step_status(&conn, &step.step_id, StepStatus::Failed)?;
                            step_repository::update_step_result(
                                &conn,
                                &step.step_id,
                                None,
                                Some(&e.to_string()),
                            )?;
                            task_repository::update_task_status(&conn, &task_id, TaskStatus::Failed)?;
                        }
                        let _ = app.emit("step:status", StepStatusEvent {
                            step_id: step.step_id.clone(),
                            task_id: task_id.clone(),
                            status: "failed".to_string(),
                            started_at: None,
                            ended_at: Some(chrono::Utc::now().to_rfc3339()),
                        });
                        return Err(e);
                    }
                }
            } else {
                // No provider specified
                match step.step_type {
                    StepType::Approval => {
                        // 1. Set step to Blocked
                        {
                            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                            step_repository::update_step_status(&conn, &step.step_id, StepStatus::Blocked)?;
                        }
                        let _ = app.emit("step:status", StepStatusEvent {
                            step_id: step.step_id.clone(),
                            task_id: task_id.clone(),
                            status: "blocked".into(),
                            started_at: None,
                            ended_at: None,
                        });

                        // 2. Wait for approval
                        let pending = app.state::<PendingApprovals>();
                        ApprovalService::wait_for_approval(pending.inner(), &step.step_id).await;

                        // 3. Re-read step from DB to check status (approved=Done or rejected=Failed)
                        let updated_step = {
                            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                            step_repository::get_step(&conn, &step.step_id)?
                        };

                        // 4. If rejected (Failed), set task to Failed and exit
                        if updated_step.status == StepStatus::Failed {
                            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                            task_repository::update_task_status(&conn, &task_id, TaskStatus::Failed)
                                .map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                            let _ = app.emit("step:status", StepStatusEvent {
                                step_id: step.step_id.clone(),
                                task_id: task_id.clone(),
                                status: "failed".into(),
                                started_at: None,
                                ended_at: None,
                            });
                            return Err(AppError::InvalidOperation("Step rejected by user".into()));
                        }
                        // If approved (Done), continue to next step
                        continue;
                    }
                    _ => {
                        // Notes, etc. - no provider needed, just mark done
                        None
                    }
                }
            };

            // Save step result if we have one
            if let Some(ref sr) = result {
                let outputs = serde_json::to_string(&sr)
                    .unwrap_or_default();
                let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                step_repository::update_step_result(
                    &conn,
                    &step.step_id,
                    Some(&outputs),
                    Some(&sr.stderr),
                )?;
            }

            // Set step to Done
            {
                let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
                step_repository::update_step_status(&conn, &step.step_id, StepStatus::Done)?;
            }
            let _ = app.emit("step:status", StepStatusEvent {
                step_id: step.step_id.clone(),
                task_id: task_id.clone(),
                status: "done".to_string(),
                started_at: None,
                ended_at: Some(chrono::Utc::now().to_rfc3339()),
            });
        }

        // All steps done - set task to Done
        {
            let conn = conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
            task_repository::update_task_status(&conn, &task_id, TaskStatus::Done)?;
        }
        let _ = app.emit("step:status", StepStatusEvent {
            step_id: String::new(),
            task_id: task_id.clone(),
            status: "done".to_string(),
            started_at: None,
            ended_at: Some(chrono::Utc::now().to_rfc3339()),
        });

        Ok(())
    }
}
