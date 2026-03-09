use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepType {
    Inspect,
    Plan,
    Approval,
    Implement,
    Test,
    Review,
    Notes,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StepStatus {
    Pending,
    Running,
    Blocked,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub step_id: String,
    pub task_id: String,
    pub step_type: StepType,
    pub provider: Option<String>,
    pub status: StepStatus,
    pub order_index: i32,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub inputs: Option<String>,
    pub outputs: Option<String>,
    pub logs: Option<String>,
    pub risk_flags: Option<String>,
}

pub trait StepRepository: Send + Sync {
    fn insert(&self, step: &Step) -> Result<(), Box<dyn std::error::Error>>;
    fn list_by_task(&self, task_id: &str) -> Result<Vec<Step>, Box<dyn std::error::Error>>;
    fn get(&self, step_id: &str) -> Result<Option<Step>, Box<dyn std::error::Error>>;
    fn update_status(
        &self,
        step_id: &str,
        status: StepStatus,
    ) -> Result<(), Box<dyn std::error::Error>>;
}
