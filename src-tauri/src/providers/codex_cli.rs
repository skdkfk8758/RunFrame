use crate::models::step::Step;
use super::traits::ProviderTrait;

pub struct CodexCliProvider;

impl ProviderTrait for CodexCliProvider {
    fn name(&self) -> &str {
        "codex-cli"
    }

    fn execute_step(&self, _step: &Step) -> Result<String, String> {
        Ok("stub: codex-cli executed".into())
    }

    fn is_available(&self) -> bool {
        true
    }
}
