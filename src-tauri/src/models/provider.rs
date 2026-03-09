use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProviderStatus {
    Available,
    Unavailable,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub provider_id: String,
    pub name: String,
    pub cli_command: String,
    pub supports_plan: bool,
    pub supports_patch: bool,
    pub supports_review: bool,
    pub supports_long_run: bool,
    pub status: ProviderStatus,
}
