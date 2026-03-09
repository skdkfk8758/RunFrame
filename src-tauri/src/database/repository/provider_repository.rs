use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::provider::{Provider, ProviderStatus};

pub struct SqliteProviderRepository;

impl SqliteProviderRepository {
    fn row_to_provider(row: &rusqlite::Row) -> rusqlite::Result<Provider> {
        Ok(Provider {
            provider_id: row.get("provider_id")?,
            name: row.get("name")?,
            cli_command: row.get("cli_command")?,
            supports_plan: row.get("supports_plan")?,
            supports_patch: row.get("supports_patch")?,
            supports_review: row.get("supports_review")?,
            supports_long_run: row.get("supports_long_run")?,
            status: parse_provider_status(&row.get::<_, String>("status")?),
        })
    }
}

pub fn list_providers(conn: &Connection) -> Result<Vec<Provider>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT provider_id, name, cli_command, supports_plan, supports_patch, supports_review, supports_long_run, status
         FROM providers",
    )?;
    let providers = stmt
        .query_map([], SqliteProviderRepository::row_to_provider)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(providers)
}

pub fn get_provider(conn: &Connection, provider_id: &str) -> Result<Provider, AppError> {
    conn.query_row(
        "SELECT provider_id, name, cli_command, supports_plan, supports_patch, supports_review, supports_long_run, status
         FROM providers WHERE provider_id = ?1",
        params![provider_id],
        SqliteProviderRepository::row_to_provider,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Provider not found: {}", provider_id))
        }
        other => AppError::Database(other),
    })
}

fn parse_provider_status(s: &str) -> ProviderStatus {
    match s {
        "available" => ProviderStatus::Available,
        "unavailable" => ProviderStatus::Unavailable,
        "error" => ProviderStatus::Error,
        _ => ProviderStatus::Unavailable,
    }
}
