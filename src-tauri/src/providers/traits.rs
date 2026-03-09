use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct StepResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
