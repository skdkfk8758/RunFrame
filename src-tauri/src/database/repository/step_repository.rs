use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::step::{Step, StepStatus, StepType};

pub struct SqliteStepRepository;

impl SqliteStepRepository {
    fn row_to_step(row: &rusqlite::Row) -> rusqlite::Result<Step> {
        Ok(Step {
            step_id: row.get("step_id")?,
            task_id: row.get("task_id")?,
            step_type: parse_step_type(&row.get::<_, String>("type")?),
            provider: row.get("provider")?,
            status: parse_step_status(&row.get::<_, String>("status")?),
            order_index: row.get("order_index")?,
            started_at: row.get("started_at")?,
            ended_at: row.get("ended_at")?,
            inputs: row.get("inputs")?,
            outputs: row.get("outputs")?,
            logs: row.get("logs")?,
            risk_flags: row.get("risk_flags")?,
        })
    }
}

pub fn insert_step(conn: &Connection, step: &Step) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO steps (step_id, task_id, type, provider, status, order_index, started_at, ended_at, inputs, outputs, logs, risk_flags)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            step.step_id,
            step.task_id,
            step_type_to_str(&step.step_type),
            step.provider,
            step_status_to_str(&step.status),
            step.order_index,
            step.started_at,
            step.ended_at,
            step.inputs,
            step.outputs,
            step.logs,
            step.risk_flags,
        ],
    )?;
    Ok(())
}

pub fn list_steps_by_task(conn: &Connection, task_id: &str) -> Result<Vec<Step>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT step_id, task_id, type, provider, status, order_index, started_at, ended_at, inputs, outputs, logs, risk_flags
         FROM steps WHERE task_id = ?1 ORDER BY order_index ASC",
    )?;
    let steps = stmt
        .query_map(params![task_id], SqliteStepRepository::row_to_step)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(steps)
}

pub fn get_step(conn: &Connection, step_id: &str) -> Result<Step, AppError> {
    conn.query_row(
        "SELECT step_id, task_id, type, provider, status, order_index, started_at, ended_at, inputs, outputs, logs, risk_flags
         FROM steps WHERE step_id = ?1",
        params![step_id],
        SqliteStepRepository::row_to_step,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Step not found: {}", step_id))
        }
        other => AppError::Database(other),
    })
}

pub fn update_step_status(
    conn: &Connection,
    step_id: &str,
    status: StepStatus,
) -> Result<(), AppError> {
    let rows = conn.execute(
        "UPDATE steps SET status = ?1 WHERE step_id = ?2",
        params![step_status_to_str(&status), step_id],
    )?;
    if rows == 0 {
        return Err(AppError::NotFound(format!("Step not found: {}", step_id)));
    }
    Ok(())
}

pub fn update_step_result(
    conn: &Connection,
    step_id: &str,
    outputs: Option<&str>,
    logs: Option<&str>,
) -> Result<(), AppError> {
    conn.execute(
        "UPDATE steps SET outputs = ?1, logs = ?2 WHERE step_id = ?3",
        params![outputs, logs, step_id],
    )?;
    Ok(())
}

fn step_type_to_str(t: &StepType) -> &'static str {
    match t {
        StepType::Inspect => "inspect",
        StepType::Plan => "plan",
        StepType::Approval => "approval",
        StepType::Implement => "implement",
        StepType::Test => "test",
        StepType::Review => "review",
        StepType::Notes => "notes",
    }
}

fn parse_step_type(s: &str) -> StepType {
    match s {
        "inspect" => StepType::Inspect,
        "plan" => StepType::Plan,
        "approval" => StepType::Approval,
        "implement" => StepType::Implement,
        "test" => StepType::Test,
        "review" => StepType::Review,
        "notes" => StepType::Notes,
        _ => StepType::Inspect,
    }
}

fn step_status_to_str(s: &StepStatus) -> &'static str {
    match s {
        StepStatus::Pending => "pending",
        StepStatus::Running => "running",
        StepStatus::Blocked => "blocked",
        StepStatus::Done => "done",
        StepStatus::Failed => "failed",
        StepStatus::Cancelled => "cancelled",
    }
}

fn parse_step_status(s: &str) -> StepStatus {
    match s {
        "pending" => StepStatus::Pending,
        "running" => StepStatus::Running,
        "blocked" => StepStatus::Blocked,
        "done" => StepStatus::Done,
        "failed" => StepStatus::Failed,
        "cancelled" => StepStatus::Cancelled,
        _ => StepStatus::Pending,
    }
}
