# Provider 실행 엔진 -- Task 분해서

## 범례

- 복잡도: 🟢 낮음 / 🟡 보통 / 🔴 높음
- 리스크: 🟢 낮음 / 🟡 보통 / 🔴 높음
- 각 Task는 2-5분 이내에 독립적으로 완료/검증 가능
- TDD: 실패하는 테스트 작성 → 구현 → 리팩토링

---

## Batch 1: 인프라 기초 (Task 1-3)

> **Batch 요약**: tokio features 추가, 관리 상태(managed state) 타입 정의, AppError 확장. 서로 의존성 없으므로 병렬 진행 가능. 완료 후 `cargo check` 통과 확인.

### Task 1: Cargo.toml에 tokio features 추가

| 항목 | 내용 |
|------|------|
| 예상 시간 | 2분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | 없음 |

**수정 파일**:
- `src-tauri/Cargo.toml`

**변경 내용**:
- `[dependencies]` 섹션에 `tokio = { version = "1", features = ["process", "io-util", "macros"] }` 추가
- 기존 `[dependencies]` 섹션의 다른 항목은 변경하지 않음

**TDD Steps**:
1. **테스트 작성**: `src-tauri/src/lib.rs` 파일 하단 혹은 별도 테스트에서 `tokio::process::Command`를 import하는 코드를 작성 → `cargo check` 시 "unresolved import" 에러 확인
2. **구현**: `src-tauri/Cargo.toml`의 `[dependencies]` 섹션 끝(`thiserror = "1"` 다음 줄)에 `tokio = { version = "1", features = ["process", "io-util", "macros"] }` 한 줄 추가
3. **리팩토링**: 불필요 — 한 줄 추가 수준

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished` (에러 없음)

---

### Task 2: process_manager.rs 생성 + services/mod.rs 등록

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | 없음 |

**신규 파일**:
- `src-tauri/src/services/process_manager.rs`

**수정 파일**:
- `src-tauri/src/services/mod.rs`

**변경 내용**:

1. `src-tauri/src/services/process_manager.rs` 신규 생성:
   - `use std::collections::HashMap;`
   - `use std::sync::{Arc, Mutex};`
   - `use tokio::process::Child;`
   - `use tokio::sync::Notify;`
   - `pub type RunningProcesses = Arc<Mutex<HashMap<String, HashMap<String, Child>>>>;` — 외측 키는 `task_id`, 내측 키는 `step_id`, 값은 `Child`
   - `pub type PendingApprovals = Arc<Mutex<HashMap<String, Arc<Notify>>>>;` — 키는 `step_id`, 값은 `Arc<Notify>`
   - `pub fn new_running_processes() -> RunningProcesses { Arc::new(Mutex::new(HashMap::new())) }` 팩토리 함수
   - `pub fn new_pending_approvals() -> PendingApprovals { Arc::new(Mutex::new(HashMap::new())) }` 팩토리 함수

2. `src-tauri/src/services/mod.rs` 수정:
   - 기존 내용(2줄): `pub mod approval;` / `pub mod task_runner;`
   - 추가: `pub mod process_manager;` (기존 2줄 아래에 추가)

**TDD Steps**:
1. **테스트 작성**: `process_manager.rs` 하단에 `#[cfg(test)] mod tests` 블록을 만들고, `new_running_processes()`를 호출하여 빈 HashMap이 반환되는지 확인하는 테스트, `new_pending_approvals()`를 호출하여 빈 HashMap이 반환되는지 확인하는 테스트 작성 → 파일이 없으므로 컴파일 실패
2. **구현**: 위의 변경 내용대로 파일 생성 및 mod.rs 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd src-tauri && cargo test --lib services::process_manager 2>&1 | tail -5
```
**기대 출력**: `test result: ok. 2 passed`

---

### Task 3: AppError에 IO/Process/Cancelled 변형 추가

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | 없음 |

**수정 파일**:
- `src-tauri/src/error.rs`

**변경 내용**:
- 기존 `AppError` enum에 3개 변형 추가:
  - `#[error("IO error: {0}")] Io(#[from] std::io::Error)` — tokio::process 관련 IO 에러 래핑
  - `#[error("Process error: {0}")] Process(String)` — 프로세스 비정상 종료(exit code != 0) 등
  - `#[error("Task cancelled")] Cancelled` — 취소 시그널
- 기존 4개 변형(`Database`, `NotFound`, `InvalidOperation`, `Serialization`)은 변경 없음
- 기존 `impl From<AppError> for String`도 변경 없음 (이미 `err.to_string()`으로 처리)

**TDD Steps**:
1. **테스트 작성**: `error.rs` 하단에 `#[cfg(test)] mod tests` 블록 추가. `AppError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "test"))` 생성 후 `.to_string()`이 `"IO error: test"`를 포함하는지 확인. `AppError::Process("exit code 1".into())`의 `.to_string()`이 `"Process error: exit code 1"`인지 확인. `AppError::Cancelled.to_string()`이 `"Task cancelled"`인지 확인 → 변형이 없으므로 컴파일 실패
2. **구현**: `error.rs`의 `AppError` enum에 3개 변형 추가
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd src-tauri && cargo test --lib error 2>&1 | tail -5
```
**기대 출력**: `test result: ok. 3 passed` (또는 테스트 개수에 따라)

---

## Batch 2: Provider 재설계 (Task 4-6)

> **Batch 요약**: ProviderKind enum dispatch 패턴 도입, 기존 Provider stub 재연결, managed state 등록. 완료 후 `cargo check` 통과 확인.

### Task 4: ProviderKind enum dispatch + resolve_provider()

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 3 (AppError 확장 — `AppError::Process` 사용) |

**수정 파일**:
- `src-tauri/src/providers/mod.rs`
- `src-tauri/src/providers/traits.rs`

**변경 내용**:

1. `src-tauri/src/providers/traits.rs` 전체 교체:
   - 기존 `ProviderTrait` trait 삭제
   - 대신 아래 struct 정의:
     ```
     use serde::{Serialize, Clone};

     #[derive(Debug, Clone, Serialize)]
     pub struct StepResult {
         pub stdout: String,
         pub stderr: String,
         pub exit_code: i32,
     }
     ```
   - `StepResult`는 Provider 실행 결과를 담는 구조체. 이후 Task 8에서 DB 저장에 사용

2. `src-tauri/src/providers/mod.rs` 전체 교체:
   - 기존 내용(`pub mod claude_code; pub mod codex_cli; pub mod traits;`) 유지
   - 추가할 내용:
     - `use crate::error::AppError;`
     - `use crate::models::step::Step;`
     - `use self::traits::StepResult;`
     - `use self::claude_code::ClaudeCodeProvider;`
     - `use self::codex_cli::CodexCliProvider;`
     - `pub enum ProviderKind { ClaudeCode(ClaudeCodeProvider), CodexCli(CodexCliProvider) }`
     - `impl ProviderKind` 블록에 두 메서드:
       - `pub async fn execute_step(&self, app: tauri::AppHandle, step: &Step) -> Result<StepResult, AppError>` — match dispatch로 각 Provider의 `execute_step` 호출 (현재는 stub body)
       - `pub fn is_available(&self) -> bool` — match dispatch로 각 Provider의 `is_available` 호출
     - `pub fn resolve_provider(name: &str) -> Option<ProviderKind>` 함수:
       - `"claude-code"` → `Some(ProviderKind::ClaudeCode(ClaudeCodeProvider))`
       - `"codex-cli"` → `Some(ProviderKind::CodexCli(CodexCliProvider))`
       - `_` → `None`

**TDD Steps**:
1. **테스트 작성**: `providers/mod.rs` 하단에 `#[cfg(test)] mod tests` 블록 추가. `resolve_provider("claude-code")`가 `Some`인지, `resolve_provider("unknown")`이 `None`인지, `resolve_provider("codex-cli")`가 `Some`인지 테스트 → enum이 없으므로 컴파일 실패
2. **구현**: 위의 변경 내용대로 `traits.rs`와 `mod.rs` 수정
3. **리팩토링**: import 정리

**검증 커맨드**:
```bash
cd src-tauri && cargo test --lib providers 2>&1 | tail -5
```
**기대 출력**: `test result: ok` (resolve_provider 테스트 통과)

---

### Task 5: Provider 시그니처를 ProviderKind에 맞춤 (stub 유지)

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | Task 4 |

**수정 파일**:
- `src-tauri/src/providers/claude_code.rs`
- `src-tauri/src/providers/codex_cli.rs`

**변경 내용**:

1. `src-tauri/src/providers/claude_code.rs` 전체 교체:
   - 기존 `ProviderTrait` impl 삭제
   - `use crate::error::AppError;`
   - `use crate::models::step::Step;`
   - `use super::traits::StepResult;`
   - `pub struct ClaudeCodeProvider;`
   - `impl ClaudeCodeProvider` 블록:
     - `pub async fn execute_step(&self, _app: tauri::AppHandle, _step: &Step) -> Result<StepResult, AppError>` — stub: `Ok(StepResult { stdout: "stub: claude-code".into(), stderr: String::new(), exit_code: 0 })` 반환
     - `pub fn is_available(&self) -> bool` — stub: `true` 반환

2. `src-tauri/src/providers/codex_cli.rs` 전체 교체:
   - 동일 패턴. `pub struct CodexCliProvider;` + 동일 메서드 시그니처. stub body에서 stdout을 `"stub: codex-cli"` 로 변경

**TDD Steps**:
1. **테스트 작성**: `cargo check` 실행 → Task 4에서 `ProviderKind::execute_step()`이 `ClaudeCodeProvider::execute_step()`을 호출하는데, 시그니처가 안 맞으면 컴파일 실패
2. **구현**: 위의 변경 내용대로 두 파일 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished` (에러 없음)

---

### Task 6: lib.rs에 RunningProcesses, PendingApprovals managed state 등록

| 항목 | 내용 |
|------|------|
| 예상 시간 | 2분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | Task 2 (process_manager.rs 존재 필요) |

**수정 파일**:
- `src-tauri/src/lib.rs`

**변경 내용**:
- `setup(|app| { ... })` 클로저 내부, `app.manage(database);` 다음 줄에 추가:
  ```
  app.manage(services::process_manager::new_running_processes());
  app.manage(services::process_manager::new_pending_approvals());
  ```
- `use tauri::Manager;`는 이미 setup 클로저 내부에 있으므로 추가 불필요

**TDD Steps**:
1. **테스트 작성**: 이 Task는 Tauri app setup 내부라 단위 테스트가 어려움. `cargo check`로 타입 정합성 확인
2. **구현**: 위의 변경 내용대로 `lib.rs` 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished` (에러 없음)

---

## Batch 3: TaskRunner 오케스트레이터 (Task 7-10)

> **Batch 요약**: TaskRunner 비동기 재구현 + Step 실행 로직 + spawn_blocking + run_task 커맨드 수정. **주의**: Task 7-10은 하나의 작업 단위로 진행해야 `cargo check`가 통과한다. TaskRunner 시그니처 변경(#7)이 기존 호출부(run_task 커맨드)와 불일치하므로, #10에서 호출부를 업데이트할 때까지 컴파일 에러가 발생한다.

### Task 7: TaskRunner::run() 비동기 시그니처 + 기본 루프 구조

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Batch 1, Batch 2 전체 완료 |

**수정 파일**:
- `src-tauri/src/services/task_runner.rs`

**변경 내용**:
- 기존 `TaskRunner` struct와 `run()` 메서드를 전체 교체
- 새 import 추가:
  - `use tauri::AppHandle;`
  - `use crate::database::Database;`
  - `use crate::error::AppError;`
  - `use crate::models::task::TaskStatus;`
  - `use crate::models::step::{StepStatus, StepType};`
  - `use crate::database::repository::{task_repository, step_repository};`
  - `use crate::services::process_manager::{RunningProcesses, PendingApprovals};`
  - `use crate::providers::{resolve_provider};`
  - `use tauri::Manager;` (emit 사용 시 필요)
- `pub struct TaskRunner;`
- `impl TaskRunner` 블록에:
  - `pub async fn run(app: AppHandle, task_id: String) -> Result<(), AppError>` 메서드:
    1. `app.state::<Database>()`로 DB 획득
    2. `app.state::<RunningProcesses>()`로 프로세스 맵 획득
    3. `app.state::<PendingApprovals>()`로 승인 맵 획득
    4. DB에서 Task 로드 (`task_repository::get_task`)
    5. Task 상태를 `Running`으로 전이 (`task_repository::update_task_status`)
    6. DB에서 Steps 로드 (`step_repository::list_steps_by_task`) — `order_index` ASC 정렬은 repository에서 이미 처리
    7. Steps 순차 루프: 각 Step에 대해:
       - Step 상태를 `Running`으로 전이 + `step:status` 이벤트 발행
       - `step.provider`가 `Some(name)`이면 → `resolve_provider(&name)`으로 Provider resolve → `provider.execute_step()` 호출 → 결과를 Step의 `outputs`/`logs`에 저장
       - `step.provider`가 `None`이고 `step.step_type`이 `Approval`이면 → Approval 분기 (Task 16에서 구현, 현재는 `// TODO: approval` 주석)
       - `step.provider`가 `None`이고 Approval이 아니면 → 바로 Done 전이 (Notes 등)
       - Step 상태를 `Done`으로 전이 + `step:status` 이벤트 발행
    8. 모든 Step 완료 후 Task를 `Done`으로 전이
    9. 에러 발생 시 현재 Step을 `Failed`로 전이 + Task를 `Failed`로 전이
  - **주의**: DB 작업은 아직 동기 호출 (Task 9에서 `spawn_blocking` 래핑)
  - **이벤트 발행 구조체**: 파일 상단에 두 개의 이벤트 페이로드 struct 정의:
    ```
    #[derive(serde::Serialize, Clone)]
    struct StepOutputEvent { step_id: String, stream: String, line: String }

    #[derive(serde::Serialize, Clone)]
    struct StepStatusEvent { step_id: String, task_id: String, status: String, started_at: Option<String>, ended_at: Option<String> }
    ```
  - `step:status` 이벤트 발행: `app.emit("step:status", StepStatusEvent { ... })`

**TDD Steps**:
1. **테스트 작성**: Task 7-10은 통합하여 진행하므로, Task 10 완료 후 `cargo check`로 검증. 단독 테스트는 시그니처 불일치로 불가.
2. **구현**: 위의 변경 내용대로 `task_runner.rs` 전체 교체
3. **리팩토링**: Task 9에서 spawn_blocking 래핑

**검증 커맨드**: Task 10 완료 후 일괄 검증
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

### Task 8: TaskRunner Step 실행 로직 — Provider resolve + execute

| 항목 | 내용 |
|------|------|
| 예상 시간 | 4분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 7 |

**수정 파일**:
- `src-tauri/src/services/task_runner.rs`

**변경 내용**:
- Task 7에서 작성한 `run()` 내부의 Step 순차 루프에서, Provider가 있는 Step 처리 로직을 구체화:
  1. `step.provider`가 `Some(ref name)`이면:
     - `resolve_provider(name)` 호출
     - `None`이면 `AppError::InvalidOperation(format!("Unknown provider: {}", name))` 반환
     - `Some(provider)`이면:
       - `provider.is_available()` 확인. `false`면 `AppError::Process(format!("{} CLI가 설치되지 않았습니다.", name))` 반환
       - `provider.execute_step(app.clone(), &step).await?` 호출
       - 결과의 `stdout`을 `step.outputs`에, `exit_code`가 0이 아니면 `AppError::Process` 반환
  2. 실행 결과를 DB에 저장: `step_repository::update_step_outputs(&conn, &step.step_id, &result.stdout, &result.stderr)` — 이 함수가 없으면 기존 `update_step_status`와 별도로 outputs/logs UPDATE 쿼리 추가 필요

- `src-tauri/src/database/repository/step_repository.rs`에 함수 추가:
  - `pub fn update_step_result(conn: &Connection, step_id: &str, outputs: Option<&str>, logs: Option<&str>) -> Result<(), AppError>` — `UPDATE steps SET outputs = ?1, logs = ?2 WHERE step_id = ?3` 쿼리

**수정 파일**:
- `src-tauri/src/services/task_runner.rs`
- `src-tauri/src/database/repository/step_repository.rs`

**TDD Steps**:
1. **테스트 작성**: `step_repository.rs`에 `update_step_result` 테스트 추가 가능. 하지만 Task 7-10 통합 진행이므로 `cargo check`로 검증
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**: Task 10 완료 후 일괄 검증

---

### Task 9: TaskRunner DB 작업을 spawn_blocking으로 래핑

| 항목 | 내용 |
|------|------|
| 예상 시간 | 4분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 7, Task 8 |

**수정 파일**:
- `src-tauri/src/services/task_runner.rs`

**변경 내용**:
- Task 7-8에서 작성한 `run()` 내부의 모든 동기 DB 호출을 `tokio::task::spawn_blocking`으로 래핑
- 패턴 예시:
  ```
  let db = app.state::<Database>();
  let db_inner = db.inner().clone();  // Database가 Clone을 구현해야 함
  let task = tokio::task::spawn_blocking(move || {
      let conn = db_inner.conn.lock().map_err(|e| AppError::InvalidOperation(e.to_string()))?;
      task_repository::get_task(&conn, &task_id_clone)
  }).await.map_err(|e| AppError::Process(e.to_string()))??;
  ```
- **주의**: `Database` struct가 `Clone`을 구현하는지 확인 필요. `Database`는 `Arc<Mutex<Connection>>`을 내부에 가지고 있으므로, `Database`에 `#[derive(Clone)]`을 추가하거나, `Arc<Database>`로 래핑
- `Database` struct 확인 후, Clone이 없으면 `src-tauri/src/database/mod.rs`에 `#[derive(Clone)]` 추가 (혹은 `Database` 내부의 `conn: Mutex<Connection>`을 `conn: Arc<Mutex<Connection>>`으로 변경)
- 모든 DB 호출 지점에 이 패턴을 적용:
  - `get_task`
  - `update_task_status` (Running 전이, Done 전이, Failed 전이)
  - `list_steps_by_task`
  - `update_step_status` (Running 전이, Done 전이, Failed 전이)
  - `update_step_result`

**추가 수정 가능 파일**:
- `src-tauri/src/database/mod.rs` (Database에 Clone derive 추가 시)

**TDD Steps**:
1. **테스트 작성**: `cargo check`로 타입 정합성 확인
2. **구현**: 위의 변경 내용대로 spawn_blocking 래핑
3. **리팩토링**: 반복되는 spawn_blocking 패턴을 헬퍼 함수로 추출 고려 (선택)

**검증 커맨드**: Task 10 완료 후 일괄 검증

---

### Task 10: run_task 커맨드 수정 — tokio::spawn + AppHandle + 에러 핸들러

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🟡 |
| 리스크 | 🔴 |
| 의존성 | Task 7, Task 8, Task 9 |

**수정 파일**:
- `src-tauri/src/commands/task.rs`

**변경 내용**:
- `run_task` 함수 시그니처에 `app: tauri::AppHandle` 인자 추가 (Tauri 2에서 `AppHandle`은 커맨드 핸들러 인자로 자동 주입됨)
- 기존 stub 로직 교체:
  1. DB에서 Task 로드, 상태를 `Queued`로 전이 (기존 동작 유지)
  2. `let app_clone = app.clone();`
  3. `let task_id_clone = task_id.clone();`
  4. `tokio::spawn(async move { ... })` 내부에서:
     - `TaskRunner::run(app_clone, task_id_clone).await` 호출
  5. spawn 외부에서: JoinHandle을 별도 `tokio::spawn`으로 모니터링:
     ```
     let app_monitor = app.clone();
     let task_id_monitor = task_id.clone();
     tokio::spawn(async move {
         let handle = tokio::spawn(async move {
             TaskRunner::run(app_clone, task_id_clone).await
         });
         if let Err(e) = handle.await {
             // panic/에러 시 Task를 Failed로 전이
             // app_monitor.state::<Database>()로 DB 접근
             // task_repository::update_task_status Failed
             // app_monitor.emit("step:status", ...) 에러 이벤트
         }
     });
     ```
     또는 더 간단하게: 단일 `tokio::spawn` 내부에서 `TaskRunner::run()`의 `Result`를 처리:
     ```
     tokio::spawn(async move {
         if let Err(e) = TaskRunner::run(app_clone.clone(), task_id_clone.clone()).await {
             // catch-all: Task를 Failed로 전이
             let db = app_clone.state::<Database>();
             let conn = db.conn.lock().unwrap();
             let _ = task_repository::update_task_status(&conn, &task_id_clone, TaskStatus::Failed);
             let _ = app_clone.emit("step:status", StepStatusEvent { task_id: task_id_clone, step_id: String::new(), status: "failed".into(), started_at: None, ended_at: None });
         }
     });
     ```
  6. IPC 응답은 즉시 `Ok(task)` 반환 (Queued 상태의 Task)
- `use crate::services::task_runner::TaskRunner;` import 추가
- `use tauri::Manager;` import 추가 (emit, state 사용)

**TDD Steps**:
1. **테스트 작성**: `cargo check`로 전체 빌드 확인. Task 7-10 통합 검증
2. **구현**: 위의 변경 내용대로 `commands/task.rs` 수정
3. **리팩토링**: StepStatusEvent struct를 task_runner.rs에서 `pub`로 export하고 commands/task.rs에서 재사용

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished` (에러 없음. Task 7-10 모두 완료 후)

---

## Batch 4: Provider CLI 실행 (Task 11-12)

> **Batch 요약**: ClaudeCode/CodexCli Provider의 실제 CLI 프로세스 실행 구현. stdout/stderr 라인별 스트리밍. is_available() 검증 포함.

### Task 11: ClaudeCodeProvider 실제 CLI 실행 구현

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🔴 |
| 리스크 | 🔴 |
| 의존성 | Batch 3 전체 완료 |

**수정 파일**:
- `src-tauri/src/providers/claude_code.rs`

**변경 내용**:
- 기존 stub body를 실제 구현으로 교체
- import 추가:
  - `use tokio::process::Command;`
  - `use tokio::io::{AsyncBufReadExt, BufReader};`
  - `use tauri::Manager;` (emit 사용)
  - `use crate::error::AppError;`
- `is_available()` 구현:
  - `std::process::Command::new("claude").arg("--version").output()` 실행
  - 성공하면 `true`, 실패하면 `false`
- `execute_step()` 구현:
  1. `is_available()` 검증. `false`면 `Err(AppError::Process("claude CLI가 설치되지 않았습니다. 설치 후 다시 시도하세요.".into()))` 반환
  2. `Command::new("claude")`로 프로세스 생성
     - `.arg("--print")` — 비대화형 모드 (claude-code CLI의 실제 인자는 확인 필요. stub으로 진행 가능)
     - `.arg(&step.inputs.clone().unwrap_or_default())` — Step의 inputs를 프롬프트로 전달
     - `.stdout(std::process::Stdio::piped())`
     - `.stderr(std::process::Stdio::piped())`
  3. `.spawn()` → `child`
  4. `child.stdout.take()`로 stdout 획득, `BufReader::new(stdout).lines()`로 라인별 읽기
  5. 각 라인마다 `app.emit("step:output", StepOutputEvent { step_id: step.step_id.clone(), stream: "stdout".into(), line })` 발행
  6. stderr도 동일 패턴으로 별도 tokio task에서 읽기 (stdout과 stderr를 동시에 읽어야 하므로 `tokio::join!` 또는 별도 `tokio::spawn` 사용)
  7. `child.wait().await`로 종료 대기 → exit code 획득
  8. `StepResult { stdout: 전체_stdout, stderr: 전체_stderr, exit_code }` 반환
- **StepOutputEvent struct**: `task_runner.rs`에서 `pub`로 export된 것을 사용하거나, 여기서 별도 정의. 일관성을 위해 `task_runner.rs`에서 export하는 것을 권장

**TDD Steps**:
1. **테스트 작성**: `claude_code.rs` 하단에 `#[cfg(test)] mod tests` 블록 추가. `is_available()`이 bool을 반환하는지 확인하는 테스트 (CLI 설치 여부에 따라 결과가 달라지므로, 반환 타입만 확인)
2. **구현**: 위의 변경 내용대로 구현
3. **리팩토링**: stdout/stderr 읽기 로직을 헬퍼 함수로 추출 (Task 12에서 재사용)

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

### Task 12: CodexCliProvider 실제 CLI 실행 구현

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | Task 11 (동일 패턴 재사용) |

**수정 파일**:
- `src-tauri/src/providers/codex_cli.rs`

**변경 내용**:
- Task 11과 동일한 패턴 적용. 차이점:
  - CLI 이름: `"codex"` (또는 `"codex-cli"` — 실제 CLI 바이너리명 확인 필요)
  - `is_available()`: `std::process::Command::new("codex").arg("--version")`
  - `execute_step()`: `Command::new("codex")` + 적절한 인자
- stdout/stderr 스트리밍 로직은 Task 11에서 추출한 헬퍼 함수를 사용하거나 동일 코드를 복사

**TDD Steps**:
1. **테스트 작성**: `is_available()` 반환 타입 확인 테스트
2. **구현**: Task 11 패턴 복제 + CLI명 변경
3. **리팩토링**: 두 Provider의 공통 로직을 유틸 함수로 추출 고려

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

## Batch 5: 프로세스 관리 + 취소 (Task 13-14)

> **Batch 요약**: 프로세스 그룹 설정, RunningProcesses 등록/해제, cancel_task에서 프로세스 kill. 🔴 리스크 Task 14가 포함되어 있으므로 격리 배치.

### Task 13: 프로세스 그룹 설정 + RunningProcesses 등록/해제

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 11 |

**수정 파일**:
- `src-tauri/src/providers/claude_code.rs`
- `src-tauri/src/providers/codex_cli.rs`

**변경 내용**:

1. 두 Provider의 `execute_step()`에 프로세스 관리 로직 추가:
   - 메서드 시그니처에 `processes: RunningProcesses` 인자 추가 (Task 4의 `ProviderKind::execute_step`에도 동일 인자 추가 필요)
   - 프로세스 spawn 시 `#[cfg(unix)] { cmd.process_group(0); }` 추가 — `use std::os::unix::process::CommandExt;`
   - spawn 후: `processes.lock().unwrap().entry(step.task_id.clone()).or_insert_with(HashMap::new).insert(step.step_id.clone(), child);`
   - 프로세스 완료/에러 후: `processes.lock().unwrap().get_mut(&step.task_id).map(|m| m.remove(&step.step_id));`

2. `src-tauri/src/providers/mod.rs`의 `ProviderKind::execute_step()` 시그니처에도 `processes: RunningProcesses` 인자 추가 + match dispatch에서 전달

3. `src-tauri/src/services/task_runner.rs`에서 `ProviderKind::execute_step()` 호출 시 `processes` 전달

**수정 파일** (추가):
- `src-tauri/src/providers/mod.rs`
- `src-tauri/src/services/task_runner.rs`

**TDD Steps**:
1. **테스트 작성**: `cargo check`로 시그니처 정합성 확인
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 프로세스 등록/해제 로직을 `process_manager.rs`의 헬퍼 함수로 추출 고려

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

### Task 14: cancel_task 커맨드 — kill 먼저 → 상태 전이

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🟡 |
| 리스크 | 🔴 |
| 의존성 | Task 13 |

**수정 파일**:
- `src-tauri/src/commands/task.rs`

**변경 내용**:
- `cancel_task` 함수 시그니처에 `processes: State<'_, RunningProcesses>` 인자 추가
- import 추가: `use crate::services::process_manager::RunningProcesses;`
- 기존 로직 재구성 (순서 중요):
  1. **프로세스 kill 먼저**: `processes.lock().unwrap()`으로 HashMap 접근 → `task_id` 키로 해당 Task의 모든 Child 조회 → 각 Child에 대해:
     - `#[cfg(unix)]`: `unsafe { libc::killpg(child.id().unwrap() as i32, libc::SIGTERM) }` 또는 `nix::sys::signal::killpg` 사용. 혹은 간단하게 `child.kill().await` 사용 (프로세스 그룹 kill은 향후 개선)
     - 간단 구현: `child.kill().await`로 시작 (프로세스 그룹 kill은 별도 개선)
  2. HashMap에서 해당 `task_id` 엔트리 제거
  3. **상태 전이**: 기존 `task.cancel(&mut steps)` 호출 (Aggregate Root 패턴 유지)
  4. DB 저장 (기존 로직 유지)
- **경쟁 조건 가드**: `processes.lock()` 범위 내에서 kill + task_id 엔트리 제거를 원자적으로 수행

**TDD Steps**:
1. **테스트 작성**: `cargo check`로 시그니처 정합성 확인. `cancel_task`의 `State<'_, RunningProcesses>` 인자가 Tauri에서 자동 주입되는지 확인
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: kill 로직을 `process_manager.rs`의 `pub async fn kill_task_processes(processes: &RunningProcesses, task_id: &str)` 함수로 추출 고려

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

## Batch 6: 승인 플로우 (Task 15-18)

> **Batch 요약**: ApprovalService 재구현, TaskRunner Approval 분기, approve_step/reject_step Notify 연동. 승인/거절 전체 플로우를 완성.

### Task 15: ApprovalService 재구현 — Notify 기반 대기/재개

| 항목 | 내용 |
|------|------|
| 예상 시간 | 4분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 2 (PendingApprovals 타입) |

**수정 파일**:
- `src-tauri/src/services/approval.rs`

**변경 내용**:
- 기존 `ApprovalService` struct와 `evaluate()` 메서드를 전체 교체
- import 추가:
  - `use std::sync::Arc;`
  - `use tokio::sync::Notify;`
  - `use crate::services::process_manager::PendingApprovals;`
- `pub struct ApprovalService;`
- `impl ApprovalService` 블록:
  - `pub async fn wait_for_approval(pending: &PendingApprovals, step_id: &str)`:
    1. `Arc::new(Notify::new())` 생성
    2. `pending.lock().unwrap().insert(step_id.to_string(), notify.clone())`으로 PendingApprovals에 등록
    3. `notify.notified().await`로 대기 (승인 또는 거절 시 깨어남)
    4. `pending.lock().unwrap().remove(step_id)`으로 PendingApprovals에서 제거
  - 기존 `evaluate()` 메서드 삭제

**TDD Steps**:
1. **테스트 작성**: `approval.rs` 하단에 `#[cfg(test)] mod tests` 블록 추가. `wait_for_approval`을 `tokio::spawn`으로 시작하고, 별도에서 `PendingApprovals`에서 Notify를 꺼내 `notify_one()` 호출하면 대기가 풀리는지 테스트 (`#[tokio::test]` 사용)
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd src-tauri && cargo test --lib services::approval 2>&1 | tail -5
```
**기대 출력**: `test result: ok. 1 passed`

---

### Task 16: TaskRunner에 Approval Step 분기 추가

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟡 |
| 의존성 | Task 7, Task 15 |

**수정 파일**:
- `src-tauri/src/services/task_runner.rs`

**변경 내용**:
- Task 7에서 `// TODO: approval` 주석으로 남겨둔 부분을 구현
- Step 순차 루프 내부에서 `step.step_type`이 `StepType::Approval`이고 `step.provider`가 `None`인 경우:
  1. Step 상태를 `Blocked`으로 전이 + DB 저장 + `step:status` 이벤트 발행 (`status: "blocked"`)
  2. `ApprovalService::wait_for_approval(&pending_approvals, &step.step_id).await` 호출
  3. 대기 후 깨어남: Step 상태를 DB에서 재조회 (`step_repository::get_step`)
  4. 재조회한 Step의 상태가 `Failed`이면 → Task를 `Failed`로 전이 + `step:status` 이벤트 발행 + 루프 종료 (return `Err`)
  5. 재조회한 Step의 상태가 `Done`이면 → 다음 Step으로 진행 (approve 경로)
  6. 그 외 상태면 → Done으로 전이하고 진행
- import 추가: `use crate::services::approval::ApprovalService;`

**TDD Steps**:
1. **테스트 작성**: `cargo check`로 컴파일 확인. Approval 분기 테스트는 통합 테스트 레벨
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

### Task 17: approve_step 커맨드 — PendingApprovals에서 Notify 조회 + notify_one()

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟡 |
| 의존성 | Task 15 |

**수정 파일**:
- `src-tauri/src/commands/step.rs`

**변경 내용**:
- `approve_step` 함수 시그니처에 `pending: State<'_, PendingApprovals>` 인자 추가
- import 추가: `use crate::services::process_manager::PendingApprovals;`
- 기존 로직의 끝(DB에 approval record 저장 + step status를 Done으로 전이한 후)에 추가:
  1. `pending.lock().unwrap().get(&step_id)` → `Some(notify)` → `notify.notify_one()` 호출
  2. `None`이면 무시 (Approval Step이 아닌 경우)

**TDD Steps**:
1. **테스트 작성**: `cargo check`로 시그니처 정합성 확인
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

### Task 18: reject_step 커맨드 — 거절 시퀀스 (DB Failed → Notify → 재조회 → Task Failed)

| 항목 | 내용 |
|------|------|
| 예상 시간 | 4분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 17 |

**수정 파일**:
- `src-tauri/src/commands/step.rs`

**변경 내용**:
- `reject_step` 함수 시그니처에 `pending: State<'_, PendingApprovals>` 인자 추가
- 기존 로직(DB에 approval record 저장 + step status를 Failed로 전이)은 유지
- 기존 로직의 끝에 추가:
  1. `pending.lock().unwrap().get(&step_id)` → `Some(notify)` → `notify.notify_one()` 호출
  2. `None`이면 무시
- **거절 시퀀스 설명** (Task 16과 연동):
  1. `reject_step` 커맨드가 DB에서 Step을 `Failed`로 전이 (기존 코드에서 이미 수행)
  2. `notify_one()` 호출로 TaskRunner를 깨움
  3. TaskRunner(Task 16에서 구현)가 깨어난 후 Step 상태를 DB에서 재조회
  4. Step이 `Failed`이므로 Task를 `Failed`로 전이하고 루프 종료

**TDD Steps**:
1. **테스트 작성**: `cargo check`로 시그니처 정합성 확인
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: approve_step/reject_step의 Notify 로직이 거의 동일하므로 헬퍼 함수 추출 고려

**검증 커맨드**:
```bash
cd src-tauri && cargo check 2>&1 | tail -1
```
**기대 출력**: `Finished`

---

## Batch 7: 프론트엔드 기반 (Task 19-20)

> **Batch 요약**: Tauri 이벤트 수신 훅 + uiStore 로그 버퍼. 프론트엔드 인프라. 서로 의존성 없으므로 병렬 진행 가능.

### Task 19: useTauriEvent.ts 훅 생성

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | 없음 |

**신규 파일**:
- `src/hooks/useTauriEvent.ts`

**변경 내용**:
- `@tauri-apps/api/event`에서 `listen` import
- `useEffect`와 함께 사용하는 커스텀 훅:
  ```typescript
  import { useEffect } from "react";
  import { listen, UnlistenFn } from "@tauri-apps/api/event";

  export function useTauriEvent<T>(
    eventName: string,
    handler: (payload: T) => void
  ) {
    useEffect(() => {
      let unlisten: UnlistenFn | undefined;
      listen<T>(eventName, (event) => {
        handler(event.payload);
      }).then((fn) => {
        unlisten = fn;
      });
      return () => {
        unlisten?.();
      };
    }, [eventName]);  // handler는 의도적으로 deps에서 제외 (호출자가 useCallback으로 안정화)
  }
  ```

**TDD Steps**:
1. **테스트 작성**: `npm run build`로 타입 검사 (React 훅은 수동 테스트가 효율적)
2. **구현**: 위의 변경 내용대로 파일 생성
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd /Users/carpdm/Workspace/RunFrame && npx tsc --noEmit 2>&1 | tail -5
```
**기대 출력**: 에러 없음

---

### Task 20: uiStore에 terminalLogs 상태 추가 (10K줄 링 버퍼)

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | 없음 |

**수정 파일**:
- `src/lib/store/uiStore.ts`

**변경 내용**:
- `UIState` 인터페이스에 추가:
  - `terminalLogs: Record<string, Array<{ stream: "stdout" | "stderr"; line: string }>>` — 키는 `step_id`, 값은 로그 배열
  - `addTerminalLog: (stepId: string, stream: "stdout" | "stderr", line: string) => void`
  - `clearTerminalLogs: (stepId: string) => void`
- Zustand store 초기값에 추가:
  - `terminalLogs: {}`
  - `addTerminalLog: (stepId, stream, line) => set((s) => { ... })`:
    - `const MAX_LINES = 10000;`
    - 해당 `stepId`의 배열에 `{ stream, line }` 추가
    - 배열 길이가 `MAX_LINES` 초과 시 앞에서부터 제거 (`.slice(-MAX_LINES)`)
  - `clearTerminalLogs: (stepId) => set((s) => { ... })`: 해당 stepId 키 삭제
- 기존 `selectedStepId`는 변경하지 않음 (이미 존재)

**TDD Steps**:
1. **테스트 작성**: `npx tsc --noEmit`으로 타입 검사
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd /Users/carpdm/Workspace/RunFrame && npx tsc --noEmit 2>&1 | tail -5
```
**기대 출력**: 에러 없음

---

## Batch 8: 프론트엔드 UI 완성 (Task 21-23)

> **Batch 요약**: TerminalPanel, DetailPanel 실시간 UI 구현 + mutations.ts 이벤트 기반 캐시 무효화.

### Task 21: TerminalPanel 구현 — step:output 이벤트 수신 + 로그 표시

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 19, Task 20 |

**수정 파일**:
- `src/components/layout/TerminalPanel.tsx`

**변경 내용**:
- 기존 placeholder 전체 교체
- import 추가:
  - `import { useCallback, useEffect, useRef } from "react";`
  - `import { useTauriEvent } from "@/hooks/useTauriEvent";`
  - `import { useUIStore } from "@/lib/store/uiStore";`
- `step:output` 이벤트 페이로드 타입 정의:
  ```typescript
  interface StepOutputPayload {
    step_id: string;
    stream: "stdout" | "stderr";
    line: string;
  }
  ```
- 컴포넌트 구현:
  1. `useUIStore`에서 `selectedStepId`, `terminalLogs`, `addTerminalLog` 획득
  2. `useTauriEvent<StepOutputPayload>("step:output", callback)` 호출:
     - callback 내부: `addTerminalLog(payload.step_id, payload.stream, payload.line)` 호출
  3. 현재 `selectedStepId`에 해당하는 로그만 필터링하여 표시
  4. `useRef`로 스크롤 컨테이너 참조 → 로그 추가 시 `scrollTop = scrollHeight`로 자동 스크롤
  5. 각 로그 라인의 `stream`에 따라 색상 구분:
     - `stdout`: `text-green-400` (기존 색상 유지)
     - `stderr`: `text-red-400`
  6. 선택된 Step이 없으면 기존 placeholder 메시지 표시

**TDD Steps**:
1. **테스트 작성**: `npx tsc --noEmit`으로 타입 검사 + `npm run build`로 빌드 확인
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd /Users/carpdm/Workspace/RunFrame && npm run build 2>&1 | tail -5
```
**기대 출력**: 빌드 성공

---

### Task 22: DetailPanel 구현 — step:status 이벤트 수신 + 승인 UI

| 항목 | 내용 |
|------|------|
| 예상 시간 | 5분 |
| 복잡도 | 🟡 |
| 리스크 | 🟡 |
| 의존성 | Task 19 |

**수정 파일**:
- `src/components/layout/DetailPanel.tsx`

**변경 내용**:
- 기존 placeholder 전체 교체
- import 추가:
  - `import { useTauriEvent } from "@/hooks/useTauriEvent";`
  - `import { useUIStore } from "@/lib/store/uiStore";`
  - `import { useQueryClient } from "@tanstack/react-query";`
  - `import { useApproveStepMutation, useRejectStepMutation } from "@/lib/query/mutations";`
  - `import { useStepQuery } from "@/hooks/useStep";` (혹은 적절한 step 조회 훅)
- `step:status` 이벤트 페이로드 타입 정의:
  ```typescript
  interface StepStatusPayload {
    step_id: string;
    task_id: string;
    status: string;
    started_at: string | null;
    ended_at: string | null;
  }
  ```
- 컴포넌트 구현:
  1. `useUIStore`에서 `selectedStepId` 획득
  2. `useQueryClient()` 획득
  3. `useTauriEvent<StepStatusPayload>("step:status", callback)` 호출:
     - callback 내부: `queryClient.invalidateQueries({ queryKey: ["steps"] })` + `queryClient.invalidateQueries({ queryKey: ["tasks"] })`
  4. `selectedStepId`가 있으면 해당 Step 데이터를 TanStack Query로 조회 + 상세 정보 표시
  5. Step 상태가 `"blocked"`이면 승인/거절 버튼 표시:
     - 승인 버튼: `useApproveStepMutation()`의 `mutate({ stepId, comment: null })` 호출
     - 거절 버튼: `useRejectStepMutation()`의 `mutate({ stepId, comment: null })` 호출
  6. 선택된 Step이 없으면 기존 placeholder 메시지 표시

**TDD Steps**:
1. **테스트 작성**: `npm run build`로 빌드 확인
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd /Users/carpdm/Workspace/RunFrame && npm run build 2>&1 | tail -5
```
**기대 출력**: 빌드 성공

---

### Task 23: mutations.ts 이벤트 기반 실시간 캐시 무효화

| 항목 | 내용 |
|------|------|
| 예상 시간 | 3분 |
| 복잡도 | 🟢 |
| 리스크 | 🟢 |
| 의존성 | Task 19 |

**수정 파일**:
- `src/lib/query/mutations.ts`

**변경 내용**:
- 파일 최상단에 이벤트 리스너 설정 함수 추가:
  - `import { listen } from "@tauri-apps/api/event";`
  - `import { QueryClient } from "@tanstack/react-query";`
- 이벤트 리스너 초기화 함수 export:
  ```typescript
  export function setupRealtimeInvalidation(queryClient: QueryClient) {
    listen("step:status", () => {
      queryClient.invalidateQueries({ queryKey: ["steps"] });
      queryClient.invalidateQueries({ queryKey: ["tasks"] });
    });
  }
  ```
- 이 함수는 앱 초기화 시점(예: `App.tsx` 또는 `main.tsx`)에서 한 번 호출:
  - `App.tsx` 혹은 `main.tsx`에서 `import { setupRealtimeInvalidation } from "@/lib/query/mutations";` + `useEffect` 내에서 `setupRealtimeInvalidation(queryClient)` 호출
- **기존 `onSuccess` 무효화는 유지** — 이벤트 기반 무효화는 백그라운드 상태 변경(TaskRunner에 의한 상태 전이)을 실시간 반영하기 위한 보완

**추가 수정 파일**:
- `src/App.tsx` 또는 `src/main.tsx` (setupRealtimeInvalidation 호출 추가)

**TDD Steps**:
1. **테스트 작성**: `npm run build`로 빌드 확인
2. **구현**: 위의 변경 내용대로 수정
3. **리팩토링**: 불필요

**검증 커맨드**:
```bash
cd /Users/carpdm/Workspace/RunFrame && npm run build 2>&1 | tail -5
```
**기대 출력**: 빌드 성공

---

## 전체 Task 요약표

| # | Task | Batch | 예상 시간 | 복잡도 | 리스크 | 의존성 |
|---|------|-------|-----------|--------|--------|--------|
| 1 | Cargo.toml tokio features 추가 | 1 | 2분 | 🟢 | 🟢 | 없음 |
| 2 | process_manager.rs 생성 + services/mod.rs 등록 | 1 | 3분 | 🟢 | 🟢 | 없음 |
| 3 | AppError에 IO/Process/Cancelled 변형 추가 | 1 | 3분 | 🟢 | 🟢 | 없음 |
| 4 | ProviderKind enum dispatch + resolve_provider() | 2 | 5분 | 🟡 | 🟡 | #3 |
| 5 | Provider 시그니처 맞춤 (stub 유지) | 2 | 3분 | 🟢 | 🟢 | #4 |
| 6 | lib.rs managed state 등록 | 2 | 2분 | 🟢 | 🟢 | #2 |
| 7 | TaskRunner::run() 비동기 시그니처 + 기본 루프 | 3 | 5분 | 🟡 | 🟡 | Batch 1,2 |
| 8 | Step 실행 로직 — Provider resolve + execute | 3 | 4분 | 🟡 | 🟡 | #7 |
| 9 | DB spawn_blocking 래핑 | 3 | 4분 | 🟡 | 🟡 | #7, #8 |
| 10 | run_task tokio::spawn + AppHandle + 에러 핸들러 | 3 | 5분 | 🟡 | 🔴 | #7, #8, #9 |
| 11 | ClaudeCodeProvider 실제 CLI 실행 구현 | 4 | 5분 | 🔴 | 🔴 | Batch 3 |
| 12 | CodexCliProvider 실제 CLI 실행 구현 | 4 | 3분 | 🟢 | 🟢 | #11 |
| 13 | 프로세스 그룹 + RunningProcesses 등록/해제 | 5 | 5분 | 🟡 | 🟡 | #11 |
| 14 | cancel_task: kill 먼저 → 상태 전이 | 5 | 5분 | 🟡 | 🔴 | #13 |
| 15 | ApprovalService 재구현 — Notify 대기/재개 | 6 | 4분 | 🟡 | 🟡 | #2 |
| 16 | TaskRunner Approval 분기 | 6 | 3분 | 🟢 | 🟡 | #7, #15 |
| 17 | approve_step Notify 연동 | 6 | 3분 | 🟢 | 🟡 | #15 |
| 18 | reject_step 거절 시퀀스 | 6 | 4분 | 🟡 | 🟡 | #17 |
| 19 | useTauriEvent.ts 훅 생성 | 7 | 3분 | 🟢 | 🟢 | 없음 |
| 20 | uiStore terminalLogs (10K줄 링 버퍼) | 7 | 3분 | 🟢 | 🟢 | 없음 |
| 21 | TerminalPanel 구현 | 8 | 5분 | 🟡 | 🟡 | #19, #20 |
| 22 | DetailPanel 구현 | 8 | 5분 | 🟡 | 🟡 | #19 |
| 23 | mutations.ts 이벤트 기반 실시간 무효화 | 8 | 3분 | 🟢 | 🟢 | #19 |

**총 예상 시간**: 약 90분
**총 Task 수**: 23개 (Plan의 Task Overview 23개 전체 커버)

---

## 최종 검증 체크리스트

Phase 단위로 다음 커맨드를 실행하여 검증:

| Phase | 포함 Batch | 검증 커맨드 |
|-------|-----------|------------|
| Phase 1 (인프라) | Batch 1, 2 | `cd src-tauri && cargo check` |
| Phase 2 (TaskRunner) | Batch 3 | `cd src-tauri && cargo check` |
| Phase 3 (Provider CLI) | Batch 4, 5 | `cd src-tauri && cargo check` |
| Phase 4 (승인 플로우) | Batch 6 | `cd src-tauri && cargo check` |
| Phase 5 (프론트엔드) | Batch 7, 8 | `npm run build` |
| 전체 통합 | 전체 | `cargo tauri dev` → 수동 플로우 확인 |

---

## Task Plan Review

### Status: READY

### Findings

| # | Task | Issue | Recommendation |
|---|------|-------|----------------|
| - | 전체 | Plan의 23개 Task가 모두 빠짐없이 분해됨 | - |
| - | Task 7-10 | 개별 검증 불가 (시그니처 불일치로 중간 상태에서 `cargo check` 실패) | Batch 3로 묶어서 일괄 진행하도록 명시 완료 |
| - | Task 11 | CLI 바이너리명/인자가 확정되지 않음 | 구현 시 `claude --version`으로 확인 후 조정. stub에서 시작 가능 |
| - | Task 9 | Database가 Clone을 구현하는지 미확인 | 구현 시 확인하여 Clone derive 추가 또는 Arc 래핑 필요. 변경 내용에 명시 완료 |
| - | Task 13 | process_group(0)이 macOS 전용 | `#[cfg(unix)]` 가드 명시 완료. Windows 미지원은 범위 외 |

### Summary

Plan 문서의 Task Overview 23개 항목을 모두 2-5분 단위의 TDD Task로 분해하였다. 의존성 순서에 따라 8개 Batch로 그룹화하였으며, 🔴 리스크 Task(#10 run_task 에러 핸들러, #11 ClaudeCode CLI 실행, #14 cancel_task kill-first)는 각각 해당 Batch에서 명확한 롤백 지점을 확보하고 있다.

모든 Task에 수정/생성할 파일의 절대 경로, 구체적 변경 내용, TDD 단계, 검증 커맨드가 포함되어 있어 구현 에이전트가 코드베이스 사전 지식 없이도 작업을 수행할 수 있다.
