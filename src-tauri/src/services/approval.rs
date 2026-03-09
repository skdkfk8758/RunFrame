pub struct ApprovalService;

impl ApprovalService {
    /// Step의 승인 판정 로직 (stub)
    pub fn evaluate(_step_id: &str) -> Result<bool, String> {
        // TODO: risk_rules 기반 자동/수동 승인 판정
        Ok(true)
    }
}
