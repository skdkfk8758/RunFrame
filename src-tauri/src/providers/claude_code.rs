use crate::models::step::Step;
use super::traits::ProviderTrait;

pub struct ClaudeCodeProvider;

impl ProviderTrait for ClaudeCodeProvider {
    fn name(&self) -> &str {
        "claude-code"
    }

    fn execute_step(&self, _step: &Step) -> Result<String, String> {
        Ok("stub: claude-code executed".into())
    }

    fn is_available(&self) -> bool {
        true
    }
}
