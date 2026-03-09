use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub project_id: String,
    pub name: String,
    pub path: String,
    pub last_opened_at: String,
}

pub trait ProjectRepository: Send + Sync {
    fn insert(&self, project: &Project) -> Result<(), Box<dyn std::error::Error>>;
    fn list(&self) -> Result<Vec<Project>, Box<dyn std::error::Error>>;
    fn get(&self, project_id: &str) -> Result<Option<Project>, Box<dyn std::error::Error>>;
}
