use serde::{Deserialize, Serialize};

use super::step::{Step, StepStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskStatus {
    Draft,
    Queued,
    Running,
    Blocked,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub task_id: String,
    pub project_id: String,
    pub title: String,
    pub objective: Option<String>,
    pub selected_policy: String,
    pub provider_binding: Option<String>,
    pub status: TaskStatus,
    pub created_at: String,
    pub updated_at: String,
}

impl Task {
    /// Aggregate Root: cancel 시 하위 Step 중 pending/running/blocked 상태인 것을 cancelled로 전환
    pub fn cancel(&mut self, steps: &mut [Step]) {
        self.status = TaskStatus::Cancelled;
        for step in steps.iter_mut() {
            match step.status {
                StepStatus::Pending | StepStatus::Running | StepStatus::Blocked => {
                    step.status = StepStatus::Cancelled;
                }
                _ => {}
            }
        }
    }
}

pub trait TaskRepository: Send + Sync {
    fn insert(&self, task: &Task) -> Result<(), Box<dyn std::error::Error>>;
    fn list_by_project(&self, project_id: &str) -> Result<Vec<Task>, Box<dyn std::error::Error>>;
    fn get(&self, task_id: &str) -> Result<Option<Task>, Box<dyn std::error::Error>>;
    fn update_status(
        &self,
        task_id: &str,
        status: TaskStatus,
    ) -> Result<(), Box<dyn std::error::Error>>;
}
