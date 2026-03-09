use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub policy_id: String,
    pub name: String,
    pub description: Option<String>,
    pub steps_template: String,
    pub default_provider: Option<String>,
    pub risk_rules: Option<String>,
}

pub trait PolicyRepository: Send + Sync {
    fn insert(&self, policy: &Policy) -> Result<(), Box<dyn std::error::Error>>;
    fn list(&self) -> Result<Vec<Policy>, Box<dyn std::error::Error>>;
    fn get(&self, policy_id: &str) -> Result<Option<Policy>, Box<dyn std::error::Error>>;
}
