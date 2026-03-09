use crate::error::AppError;
use crate::models::step::Step;
use crate::services::process_manager::RunningProcesses;
use crate::services::task_runner::StepOutputEvent;
use super::traits::StepResult;
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};
use tauri::Emitter;

pub struct ClaudeCodeProvider;

impl ClaudeCodeProvider {
    pub async fn execute_step(&self, app: tauri::AppHandle, step: &Step, processes: RunningProcesses) -> Result<StepResult, AppError> {
        let input = step.inputs.clone().unwrap_or_default();

        let mut child = Command::new("claude")
            .arg("--print")
            .arg(&input)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| AppError::Process(format!("Failed to start claude CLI: {}. Is it installed?", e)))?;

        // Register process for cancellation support
        let pid = child.id().unwrap_or(0);
        let task_id = step.task_id.clone();
        let sid = step.step_id.clone();
        if let Ok(mut map) = processes.lock() {
            map.entry(task_id.clone()).or_default().insert(sid.clone(), pid);
        }

        let stdout = child.stdout.take().expect("stdout piped");
        let stderr = child.stderr.take().expect("stderr piped");

        let step_id = step.step_id.clone();
        let step_id2 = step.step_id.clone();
        let app2 = app.clone();

        // Read stdout and stderr concurrently
        let stdout_handle = tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            let mut full_output = String::new();
            while let Ok(Some(line)) = lines.next_line().await {
                let _ = app.emit("step:output", StepOutputEvent {
                    step_id: step_id.clone(),
                    stream: "stdout".into(),
                    line: line.clone(),
                });
                full_output.push_str(&line);
                full_output.push('\n');
            }
            full_output
        });

        let stderr_handle = tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            let mut full_output = String::new();
            while let Ok(Some(line)) = lines.next_line().await {
                let _ = app2.emit("step:output", StepOutputEvent {
                    step_id: step_id2.clone(),
                    stream: "stderr".into(),
                    line: line.clone(),
                });
                full_output.push_str(&line);
                full_output.push('\n');
            }
            full_output
        });

        let (stdout_result, stderr_result) = tokio::join!(stdout_handle, stderr_handle);
        let stdout_text = stdout_result.map_err(|e| AppError::Process(e.to_string()))?;
        let stderr_text = stderr_result.map_err(|e| AppError::Process(e.to_string()))?;

        let status = child.wait().await?;
        let exit_code = status.code().unwrap_or(-1);

        // Deregister process after completion
        if let Ok(mut map) = processes.lock() {
            if let Some(step_map) = map.get_mut(&task_id) {
                step_map.remove(&sid);
            }
        }

        Ok(StepResult {
            stdout: stdout_text,
            stderr: stderr_text,
            exit_code,
        })
    }

    pub fn is_available(&self) -> bool {
        std::process::Command::new("claude")
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}
