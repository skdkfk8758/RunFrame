pub mod claude_code;
pub mod codex_cli;
pub mod traits;

use crate::error::AppError;
use crate::models::step::Step;
use self::traits::StepResult;
use self::claude_code::ClaudeCodeProvider;
use self::codex_cli::CodexCliProvider;

pub enum ProviderKind {
    ClaudeCode(ClaudeCodeProvider),
    CodexCli(CodexCliProvider),
}

impl ProviderKind {
    pub async fn execute_step(&self, app: tauri::AppHandle, step: &Step, processes: crate::services::process_manager::RunningProcesses) -> Result<StepResult, AppError> {
        match self {
            ProviderKind::ClaudeCode(p) => p.execute_step(app, step, processes).await,
            ProviderKind::CodexCli(p) => p.execute_step(app, step, processes).await,
        }
    }

    pub fn is_available(&self) -> bool {
        match self {
            ProviderKind::ClaudeCode(p) => p.is_available(),
            ProviderKind::CodexCli(p) => p.is_available(),
        }
    }
}

pub fn resolve_provider(name: &str) -> Option<ProviderKind> {
    match name {
        "claude-code" => Some(ProviderKind::ClaudeCode(ClaudeCodeProvider)),
        "codex-cli" => Some(ProviderKind::CodexCli(CodexCliProvider)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_claude_code() {
        assert!(resolve_provider("claude-code").is_some());
    }

    #[test]
    fn test_resolve_codex_cli() {
        assert!(resolve_provider("codex-cli").is_some());
    }

    #[test]
    fn test_resolve_unknown() {
        assert!(resolve_provider("unknown").is_none());
    }
}
