use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::approval::{ApprovalAction, ApprovalRecord, ApprovalTrigger};

pub struct SqliteApprovalRepository;

impl SqliteApprovalRepository {
    fn row_to_approval(row: &rusqlite::Row) -> rusqlite::Result<ApprovalRecord> {
        Ok(ApprovalRecord {
            approval_id: row.get("approval_id")?,
            step_id: row.get("step_id")?,
            trigger: parse_trigger(&row.get::<_, String>("trigger")?),
            action: parse_action(&row.get::<_, String>("action")?),
            comment: row.get("comment")?,
            created_at: row.get("created_at")?,
        })
    }
}

pub fn insert_approval(conn: &Connection, record: &ApprovalRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO approval_records (approval_id, step_id, trigger, action, comment, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            record.approval_id,
            record.step_id,
            trigger_to_str(&record.trigger),
            action_to_str(&record.action),
            record.comment,
            record.created_at,
        ],
    )?;
    Ok(())
}

pub fn list_approvals_by_step(
    conn: &Connection,
    step_id: &str,
) -> Result<Vec<ApprovalRecord>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT approval_id, step_id, trigger, action, comment, created_at
         FROM approval_records WHERE step_id = ?1 ORDER BY created_at ASC",
    )?;
    let records = stmt
        .query_map(
            params![step_id],
            SqliteApprovalRepository::row_to_approval,
        )?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(records)
}

fn trigger_to_str(t: &ApprovalTrigger) -> &'static str {
    match t {
        ApprovalTrigger::PlanComplete => "plan_complete",
        ApprovalTrigger::RiskFile => "risk_file",
        ApprovalTrigger::TestFailure => "test_failure",
        ApprovalTrigger::Deletion => "deletion",
    }
}

fn parse_trigger(s: &str) -> ApprovalTrigger {
    match s {
        "plan_complete" => ApprovalTrigger::PlanComplete,
        "risk_file" => ApprovalTrigger::RiskFile,
        "test_failure" => ApprovalTrigger::TestFailure,
        "deletion" => ApprovalTrigger::Deletion,
        _ => ApprovalTrigger::PlanComplete,
    }
}

fn action_to_str(a: &ApprovalAction) -> &'static str {
    match a {
        ApprovalAction::Approve => "approve",
        ApprovalAction::Reject => "reject",
        ApprovalAction::Retry => "retry",
    }
}

fn parse_action(s: &str) -> ApprovalAction {
    match s {
        "approve" => ApprovalAction::Approve,
        "reject" => ApprovalAction::Reject,
        "retry" => ApprovalAction::Retry,
        _ => ApprovalAction::Approve,
    }
}
