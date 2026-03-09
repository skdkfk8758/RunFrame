use crate::database::Database;

pub struct TaskRunner;

impl TaskRunner {
    /// Task의 Step들을 순차 실행하는 오케스트레이터 (stub)
    pub fn run(_db: &Database, _task_id: &str) -> Result<(), String> {
        // TODO: 실제 Provider 호출, Step 상태 전이 구현
        Ok(())
    }
}
