use crate::models::step::Step;

pub trait ProviderTrait: Send + Sync {
    fn name(&self) -> &str;
    fn execute_step(&self, step: &Step) -> Result<String, String>;
    fn is_available(&self) -> bool;
}
