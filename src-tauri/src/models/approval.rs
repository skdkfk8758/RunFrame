use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApprovalTrigger {
    PlanComplete,
    RiskFile,
    TestFailure,
    Deletion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApprovalAction {
    Approve,
    Reject,
    Retry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub approval_id: String,
    pub step_id: String,
    pub trigger: ApprovalTrigger,
    pub action: ApprovalAction,
    pub comment: Option<String>,
    pub created_at: String,
}

pub trait ApprovalRepository: Send + Sync {
    fn insert(&self, record: &ApprovalRecord) -> Result<(), Box<dyn std::error::Error>>;
    fn list_by_step(
        &self,
        step_id: &str,
    ) -> Result<Vec<ApprovalRecord>, Box<dyn std::error::Error>>;
    fn get(
        &self,
        approval_id: &str,
    ) -> Result<Option<ApprovalRecord>, Box<dyn std::error::Error>>;
}
