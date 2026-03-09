use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::policy::Policy;

pub struct SqlitePolicyRepository;

impl SqlitePolicyRepository {
    fn row_to_policy(row: &rusqlite::Row) -> rusqlite::Result<Policy> {
        Ok(Policy {
            policy_id: row.get("policy_id")?,
            name: row.get("name")?,
            description: row.get("description")?,
            steps_template: row.get("steps_template")?,
            default_provider: row.get("default_provider")?,
            risk_rules: row.get("risk_rules")?,
        })
    }
}

pub fn insert_policy(conn: &Connection, policy: &Policy) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO policies (policy_id, name, description, steps_template, default_provider, risk_rules)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            policy.policy_id,
            policy.name,
            policy.description,
            policy.steps_template,
            policy.default_provider,
            policy.risk_rules,
        ],
    )?;
    Ok(())
}

pub fn list_policies(conn: &Connection) -> Result<Vec<Policy>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT policy_id, name, description, steps_template, default_provider, risk_rules
         FROM policies ORDER BY name ASC",
    )?;
    let policies = stmt
        .query_map([], SqlitePolicyRepository::row_to_policy)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(policies)
}

pub fn get_policy(conn: &Connection, policy_id: &str) -> Result<Policy, AppError> {
    conn.query_row(
        "SELECT policy_id, name, description, steps_template, default_provider, risk_rules
         FROM policies WHERE policy_id = ?1",
        params![policy_id],
        SqlitePolicyRepository::row_to_policy,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Policy not found: {}", policy_id))
        }
        other => AppError::Database(other),
    })
}
