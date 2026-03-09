# Provider 실행 엔진 -- Context & Decisions

## Background

MVP 스캐폴딩과 프로젝트 UI 연결이 완료되어 Task/Step CRUD, Policy/Provider 조회, 프론트엔드 레이어(types → api → queries → mutations → hooks → components)가 동작한다.

그러나 핵심 실행 파이프라인은 전부 stub이다:
- `TaskRunner::run()`은 빈 `Ok(())`를 반환
- `ProviderTrait::execute_step()`은 동기 시그니처로 외부 프로세스 실행 불가
- `ApprovalService::evaluate()`는 항상 `true` 반환
- `TerminalPanel`과 `DetailPanel`은 정적 placeholder

이번 작업으로 "Task 실행 → 실시간 출력 → 승인 대기 → 완료" 전체 플로우를 동작시킨다.

## Key Decisions

| Decision | Rationale | Alternatives Considered |
|----------|-----------|------------------------|
| `tokio::process::Command`로 CLI 실행 | Tauri 2가 tokio 런타임을 내장. 추가 의존성 없이 비동기 프로세스 관리 가능 | `std::process::Command` -- 블로킹이라 tokio 런타임과 충돌 |
| `app.emit()`으로 이벤트 스트리밍 | Tauri 2 네이티브 API. 가장 단순한 프론트엔드 전달 경로 | Tauri Channel API -- IPC 응답 스트리밍용이라 브로드캐스트 패턴에 부적합 |
| 이중 이벤트 채널 (`step:output` + `step:status`) | 출력 스트림과 상태 시그널을 분리하여 프론트엔드에서 독립적으로 처리. TerminalPanel은 output만, DetailPanel은 status만 구독 | 단일 이벤트 -- 프론트엔드에서 매번 타입 분기 필요 |
| **`ProviderKind` enum dispatch (trait object 미사용)** | Provider가 ClaudeCode, CodexCli 2개뿐이므로 enum match로 충분. `async fn in trait`의 object safety 문제를 회피하며, `async-trait` 크레이트 의존성도 불필요. `providers/mod.rs`에 `ProviderKind` enum + `resolve_provider()` 팩토리 함수 배치 | `dyn ProviderTrait` + `async-trait` -- object safety를 위해 추가 크레이트 필요. `Pin<Box<dyn Future>>` 수동 반환 -- 보일러플레이트 과다 |
| `Arc<Mutex<HashMap<String, HashMap<String, Child>>>>` managed state | task_id -> step_id -> Child 2단계 구조. `cancel_task`에서 task_id로 직접 조회 가능. 프로세스 kill을 상태 전이보다 먼저 수행 | 기존 `HashMap<String, Child>` (step_id 키) -- cancel_task에서 task_id로 조회 불가, 상태 전이 후 Running Step을 찾을 수 없음 |
| `tokio::sync::Notify`로 승인 대기 | 가벼운 동기화 프리미티브. `notified().await`로 비동기 대기, `notify_one()`으로 재개. Approval Step의 Blocked 상태와 자연스럽게 매핑 | `oneshot` 채널 -- 거절 시그널 전달에는 유리하나, Notify보다 무거움. `tokio::sync::watch` -- 과잉 |
| **거절 시 Notify + DB 재조회 패턴** | `reject_step`이 DB에서 Step을 Failed로 전이한 후 `notify_one()`으로 TaskRunner를 깨움. TaskRunner는 깨어난 후 Step 상태를 DB에서 재조회하여 Failed면 Task를 Failed로 전이하고 루프 종료. 단방향 Notify로 양방향(승인/거절) 시그널을 처리 | `oneshot<bool>` 채널 -- approve/reject 결과를 직접 전달하지만 채널 생성/소비 관리가 복잡 |
| **기존 `AppError` 확장 (별도 `EngineError` 없음)** | `AppError`에 IO/Process/Cancelled 변형을 직접 추가. 에러 타입 통합으로 변환 보일러플레이트 제거 | 별도 `EngineError` + `From<EngineError> for AppError` -- 불필요한 복잡도 |
| DB 작업을 `spawn_blocking`으로 래핑 | 현재 `rusqlite` + `std::sync::Mutex` 패턴은 동기 블로킹. tokio 워커 스레드 점유를 방지 | 비동기 DB 전환 (sqlx 등) -- 현 단계에서 과도한 리팩토링. DB 작업이 경량(단건 UPDATE)이므로 `spawn_blocking`으로 충분 |
| 프로세스 그룹 단위 kill | `Child::kill()`은 자식만 종료. 손자 프로세스(claude CLI 하위)가 잔류할 수 있음. `process_group(0)` 설정 후 `killpg`로 그룹 전체 종료 | 단순 `kill()` -- 좀비 프로세스 위험 |
| `process_manager.rs` 별도 모듈 분리 | RunningProcesses/PendingApprovals 타입과 헬퍼 함수를 한 곳에 응집. TaskRunner, commands 양쪽에서 참조 | TaskRunner 내부에 인라인 -- 커맨드 핸들러에서도 접근 필요하므로 분리가 적절 |
| 프론트엔드 로그를 uiStore에 저장 | Step별 로그 버퍼를 Zustand로 관리. Step 선택 전환 시 이전 로그 유지. **최대 10,000줄 링 버퍼**로 메모리 관리 | React state -- 컴포넌트 언마운트 시 소실. TanStack Query -- 이벤트 스트리밍 데이터에 부적합 |
| **`tokio::spawn` 시 `AppHandle` clone 전달** | `State<'_, T>` 라이프타임이 커맨드 핸들러 호출 기간에만 유효하므로, `AppHandle.clone()`을 spawn에 전달하고 내부에서 `app_handle.state::<T>()`로 재획득 | `State.inner().clone()` -- 가능하지만 여러 State를 개별 clone하는 것보다 AppHandle 하나를 전달하는 것이 깔끔 |
| **TaskRunner panic/에러 시 catch-all 복구** | `tokio::spawn`의 JoinHandle 결과를 모니터링. panic/에러 시 Task를 Failed로 전이하고 `step:status` 이벤트 발행. Running 상태에 영원히 머무는 것을 방지 | 모니터링 없음 -- Task가 Running 상태에 stuck되어 사용자에게 무응답으로 보임 |

## Technical Context

### 기존 코드 패턴

**DB 접근 패턴** (`commands/task.rs`):
```rust
let conn = db.conn.lock().map_err(|e| e.to_string())?;
task_repository::update_task_status(&conn, &task_id, TaskStatus::Queued)?;
```
- `Database.conn`은 `std::sync::Mutex<Connection>`
- 모든 커맨드에서 동일 패턴 사용
- TaskRunner에서는 `spawn_blocking` 내부에서 이 패턴 유지

**Aggregate Root 패턴** (`models/task.rs`):
```rust
task.cancel(&mut steps);  // Task가 하위 Step 상태 전이 관장
```
- Task가 Step의 상태 전이를 관장하는 DDD-Lite 패턴
- 이 패턴을 유지하면서 TaskRunner가 상태 전이를 DB에 반영

**Tauri IPC 패턴** (`lib.rs`):
- `app.manage(database)` → `State<'_, Database>`로 주입
- RunningProcesses, PendingApprovals도 동일 패턴으로 등록/주입

**프론트엔드 이벤트 수신**:
```typescript
import { listen } from '@tauri-apps/api/event';
const unlisten = await listen('step:output', (event) => { ... });
// cleanup: unlisten()
```

### 이벤트 페이로드 구조

```rust
// step:output
#[derive(Serialize, Clone)]
struct StepOutputEvent {
    step_id: String,
    stream: String,    // "stdout" | "stderr"
    line: String,
}

// step:status
#[derive(Serialize, Clone)]
struct StepStatusEvent {
    step_id: String,
    task_id: String,
    status: String,    // "running" | "blocked" | "done" | "failed" | "cancelled"
    started_at: Option<String>,
    ended_at: Option<String>,
}
```

### ProviderKind Enum Dispatch 구조

```rust
// providers/mod.rs
pub enum ProviderKind {
    ClaudeCode(ClaudeCodeProvider),
    CodexCli(CodexCliProvider),
}

impl ProviderKind {
    pub async fn execute_step(&self, app: AppHandle, step: &Step, processes: RunningProcesses) -> Result<StepResult, AppError> {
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
```

### 거절 시퀀스 (reject_step -> TaskRunner 중단)

```
1. 사용자가 reject_step IPC 호출
2. reject_step 커맨드:
   a. DB에서 해당 Step을 Failed로 전이
   b. PendingApprovals에서 step_id로 Notify 조회
   c. notify_one() 호출
3. TaskRunner (notified().await에서 깨어남):
   a. Step 상태를 DB에서 재조회
   b. Step이 Failed -> Task를 Failed로 전이
   c. step:status 이벤트 발행 (step Failed + task Failed)
   d. 루프 종료
```

### 주의사항

- `tokio::process::Command`는 Tauri 2의 tokio 런타임에서 직접 사용 가능하지만, `process` feature가 필요. Tauri가 re-export하지 않으므로 `Cargo.toml`에 tokio 직접 의존성 추가 필요.
- `CommandExt::process_group(0)`은 `std::os::unix` 전용. Windows 빌드 시 `#[cfg(unix)]` 가드 필요. 현재 프로젝트는 macOS 타겟이므로 당장 문제 없으나, 향후 Windows 지원 시 `Job Object` 기반 대안 필요.
- `approve_step`/`reject_step` 커맨드가 PendingApprovals managed state를 추가로 받아야 하므로 시그니처 변경 필요. Tauri 2에서 `State<'_>` 인자는 여러 개 가능.
- `step:output` 이벤트 발행 시 `app.emit("step:output", payload)` 사용. `emit_to`는 특정 윈도우 지정이 필요한 경우에만 사용 (현재 단일 윈도우이므로 `emit`으로 충분).
- `uiStore.ts`의 `selectedStepId`와 `setSelectedStepId`는 이미 구현되어 있으므로 프론트엔드 Task에서 중복 추가하지 않는다.
- `mutations.ts`의 `useApproveStepMutation`과 `useRejectStepMutation`에 `onSuccess` 캐시 무효화가 이미 구현되어 있으므로 중복하지 않는다. 이벤트 기반 실시간 무효화만 추가.

## Open Questions

| # | 질문 | 맥락 | 해결 시점 |
|---|------|------|-----------|
| Q1 | ~~거절 시 TaskRunner에게 중단을 알리는 최선의 방법은?~~ | **해결됨**: Notify + DB 재조회 패턴 채택. reject_step이 DB에서 Step을 Failed로 전이 후 notify_one() 호출. TaskRunner는 깨어난 후 Step 상태를 재조회하여 Failed면 Task Failed 전이 및 루프 종료 | ~~Phase 4 구현 시~~ 해결 |
| Q2 | tokio의 `process` feature를 Tauri 2가 이미 활성화하고 있는가? | `cargo tree`로 확인 필요. 활성화되지 않았다면 `Cargo.toml`에 명시적 추가 | Phase 1 Task #1 |
| Q3 | `BufReader::lines()`가 프로세스 종료 시 즉시 EOF를 반환하는가? | 프로세스가 비정상 종료(SIGKILL)될 때 파이프가 깨끗하게 닫히는지 확인 필요 | Phase 3 구현 시 |
