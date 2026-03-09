# Provider 실행 엔진 -- Strategic Plan

## Overview

현재 stub 상태인 TaskRunner, ProviderTrait, ApprovalService를 실제 동작하는 비동기 실행 엔진으로 구현한다. `tokio::process::Command`로 외부 CLI(claude-code, codex-cli)를 실행하고, `app.emit()`으로 stdout/stderr를 실시간 스트리밍하며, `tokio::sync::Notify`로 Approval Step 대기/재개를 처리한다. 프론트엔드의 TerminalPanel과 DetailPanel도 이벤트 리스너를 연결하여 실시간 UI를 완성한다.

## Architecture Impact

### 수정 파일 (15개)

| 파일 | 변경 유형 |
|------|-----------|
| `src-tauri/Cargo.toml` | tokio features 추가 (`process`, `io-util`). `async-trait` 불필요 |
| `src-tauri/src/lib.rs` | managed state 등록 (RunningProcesses, PendingApprovals) |
| `src-tauri/src/error.rs` | 기존 `AppError`에 IO/Process/Cancelled 변형 추가 |
| `src-tauri/src/providers/mod.rs` | `ProviderKind` enum 정의 + `resolve_provider()` 함수 + match dispatch |
| `src-tauri/src/providers/traits.rs` | `ProviderTrait` 비동기 재설계 (enum dispatch용, trait object 불필요) |
| `src-tauri/src/providers/claude_code.rs` | 실제 CLI 실행 구현 |
| `src-tauri/src/providers/codex_cli.rs` | 실제 CLI 실행 구현 |
| `src-tauri/src/services/mod.rs` | `process_manager` 모듈 등록 추가 |
| `src-tauri/src/services/task_runner.rs` | 비동기 오케스트레이터 구현 |
| `src-tauri/src/services/approval.rs` | Notify 기반 대기/재개 로직 |
| `src-tauri/src/commands/task.rs` | `run_task`에서 `tokio::spawn`, `cancel_task`에서 프로세스 kill |
| `src-tauri/src/commands/step.rs` | `approve_step`/`reject_step`에서 Notify 연동 |
| `src/components/layout/TerminalPanel.tsx` | `step:output` 이벤트 수신 + 로그 표시 |
| `src/components/layout/DetailPanel.tsx` | `step:status` 이벤트 수신 + 승인 UI |
| `src/lib/store/uiStore.ts` | `terminalLogs` 버퍼 상태 추가 |

### 신규 파일 (2개)

| 파일 | 용도 |
|------|------|
| `src-tauri/src/services/process_manager.rs` | RunningProcesses 타입 정의 + kill 헬퍼 |
| `src/hooks/useTauriEvent.ts` | `listen()` 래핑 훅 (cleanup 자동화) |

### 의존성 변경

- Rust: `tokio` features에 `process`, `io-util` 추가 (Tauri 2가 tokio를 이미 포함하므로 re-export 또는 feature flag 확인 필요. 필요 시 `tokio = { version = "1", features = ["process", "io-util"] }` 명시)
- Rust: `async-trait` 크레이트 **불필요** -- Provider가 2개뿐이므로 enum dispatch 패턴으로 object safety 문제를 회피
- npm: 추가 없음 (`@tauri-apps/api`의 `listen`은 이미 포함)

## Phase 구분

### Phase 1: 인프라 (Managed State + Error + Provider 재설계)

엔진의 기반 타입과 상태를 정의한다. 이 Phase 완료 후 `cargo check` 통과.

| # | Task | Size | Files | Dependencies |
|---|------|------|-------|-------------|
| 1 | `Cargo.toml`에 tokio features 추가 (`process`, `io-util`) + `cargo check`로 tokio process 사용 가능 확인 | S | 1 | none |
| 2 | `process_manager.rs` 생성: `RunningProcesses` (`Arc<Mutex<HashMap<String, HashMap<String, Child>>>>`로 `task_id -> step_id -> Child` 구조), `PendingApprovals` 타입 정의. `services/mod.rs`에 `mod process_manager;` 등록 추가 | S | 2 | none |
| 3 | `error.rs`의 기존 `AppError`에 IO/Process/Cancelled 변형 추가 (별도 `EngineError` 없이 `AppError`를 확장) | S | 1 | none |
| 4 | `providers/mod.rs`에 `ProviderKind` enum 정의 (`ClaudeCode`, `CodexCli`) + match dispatch `execute_step()` 메서드 구현. `providers/traits.rs`의 `ProviderTrait`은 enum dispatch용 내부 인터페이스로 재설계 (`async fn` 사용 가능, trait object 불필요). `resolve_provider(name: &str) -> Option<ProviderKind>` 팩토리 함수 추가. `provider`가 `None`인 Step(Approval, Notes 등)은 provider 실행을 skip하는 분기를 명시 | M | 2 | #3 |
| 5 | `ClaudeCodeProvider`, `CodexCliProvider` 시그니처를 `ProviderKind` enum dispatch에 맞춤 (stub body 유지) | S | 2 | #4 |
| 6 | `lib.rs`에 `RunningProcesses`, `PendingApprovals` managed state 등록 | S | 1 | #2 |

**검증**: `cargo check` 성공

### Phase 2: TaskRunner 오케스트레이터

Step 순차 실행 + 상태 전이 + 이벤트 발행을 구현한다.

**주의**: Task #7~#10은 함께 완료해야 `cargo check`가 통과한다. `TaskRunner::run()` 시그니처 변경(#7)이 기존 호출부(`run_task` 커맨드)와 불일치하므로, #10에서 호출부를 업데이트할 때까지 컴파일 에러가 발생한다. 따라서 #7~#10을 하나의 작업 단위로 진행할 것.

| # | Task | Size | Files | Dependencies |
|---|------|------|-------|-------------|
| 7 | `TaskRunner::run()` 비동기 재구현: DB 로드 -> Task Running 전이 -> Steps 순차 루프 -> 완료/실패 전이 | L | 1 | Phase 1 |
| 8 | `TaskRunner` 내 Step 실행 로직: `providers/mod.rs`의 `resolve_provider()`로 Provider resolve -> `ProviderKind::execute_step()` 호출 -> 결과 DB 저장 -> `step:status` 이벤트 발행. `provider`가 `None`인 Step(Approval, Notes)은 provider 실행 skip | M | 2 | #7 |
| 9 | `TaskRunner` 내 DB 작업을 `spawn_blocking`으로 래핑 (Tiger T1 대응) | S | 1 | #7 |
| 10 | `run_task` 커맨드 수정: `AppHandle.clone()`을 `tokio::spawn`에 전달. spawn된 태스크 내부에서 `app_handle.state::<Database>()`, `app_handle.state::<RunningProcesses>()`, `app_handle.state::<PendingApprovals>()`로 상태 획득. JoinHandle 결과를 모니터링하는 에러 핸들러 추가: panic/에러 발생 시 Task를 Failed로 전이하고 `step:status` 이벤트 발행 (catch-all) | M | 1 | #7 |

**검증**: `cargo check` 성공 (#7~#10 모두 완료 후) + stub Provider로 Task 실행 시 Step 상태 전이 확인 (`cargo tauri dev`)

### Phase 3: Provider CLI 실행

실제 외부 프로세스 생성 + stdout/stderr 스트리밍을 구현한다.

| # | Task | Size | Files | Dependencies |
|---|------|------|-------|-------------|
| 11 | `ClaudeCodeProvider::execute_step` 구현: `tokio::process::Command` + BufReader 라인별 읽기 + `step:output` 이벤트 발행. **execute_step 호출 전 `is_available()` 검증 추가**: CLI 미설치 시 사용자 친화적 에러 메시지 반환 ("claude CLI가 설치되지 않았습니다. 설치 후 다시 시도하세요.") | L | 1 | Phase 2 |
| 12 | `CodexCliProvider::execute_step` 구현: 동일 패턴 (CLI 경로/인자만 다름). **is_available() 검증 포함** | M | 1 | #11 |
| 13 | 프로세스 그룹 설정 + RunningProcesses 등록/해제 로직 (Tiger T2 대응). RunningProcesses 키 체계: `task_id -> HashMap<step_id, Child>` | M | 2 | #11 |
| 14 | `cancel_task` 커맨드 수정: RunningProcesses에서 `task_id`로 직접 프로세스 조회 + kill **이후** `task.cancel()` 호출 (프로세스 kill을 상태 전이보다 먼저 수행하여 Running Step 조회 문제 방지) | M | 1 | #13 |

**검증**: `cargo check` + `cargo tauri dev`로 실제 CLI 실행 + 출력 확인 (stdout 로그)

### Phase 4: 승인 플로우

Approval Step에서 Blocked 대기 + 사용자 승인/거절을 구현한다.

| # | Task | Size | Files | Dependencies |
|---|------|------|-------|-------------|
| 15 | `ApprovalService` 재구현: PendingApprovals에 Notify 삽입 + `notified().await` 대기 | M | 1 | Phase 2 |
| 16 | `TaskRunner`에 Approval Step 분기 추가: `step_type == Approval`이면 Blocked 전이 + ApprovalService 호출 | S | 1 | #15 |
| 17 | `approve_step` 커맨드 수정: PendingApprovals에서 Notify 조회 + `notify_one()` | M | 1 | #15 |
| 18 | `reject_step` 커맨드 수정: 구체적 거절 시퀀스 구현 -- (1) `reject_step`이 DB에서 해당 Step을 Failed로 전이, (2) PendingApprovals에서 해당 step_id의 Notify를 조회하여 `notify_one()` 호출, (3) TaskRunner가 `notified().await`에서 깨어난 후 Step 상태를 DB에서 재조회, (4) Step이 Failed이면 Task를 Failed로 전이하고 루프 종료 + `step:status` 이벤트 발행 | M | 1 | #17 |

**검증**: Approval Step 포함 Task 실행 -> Blocked 상태 -> approve/reject IPC 호출 -> 상태 전이 확인

### Phase 5: 프론트엔드 연결

TerminalPanel, DetailPanel에 이벤트 리스너를 연결하여 실시간 UI를 완성한다.

| # | Task | Size | Files | Dependencies |
|---|------|------|-------|-------------|
| 19 | `useTauriEvent.ts` 훅 생성: `listen()` + useEffect cleanup | S | 1 | none |
| 20 | `uiStore.ts`에 `terminalLogs` 상태 추가 (step별 로그 버퍼). **최대 10,000줄 링 버퍼** 적용: step별 로그가 10,000줄을 초과하면 오래된 항목부터 제거하여 브라우저 메모리 누수 방지. 참고: `selectedStepId`는 이미 구현되어 있으므로 추가 불필요 | S | 1 | none |
| 21 | `TerminalPanel.tsx` 구현: `step:output` 이벤트 수신 + 기존 `selectedStepId` 활용하여 필터 + 자동 스크롤 + stdout/stderr 색상 구분 | M | 1 | #19, #20 |
| 22 | `DetailPanel.tsx` 구현: `step:status` 이벤트 수신 + 쿼리 캐시 무효화 + Blocked 시 승인/거절 버튼 | M | 1 | #19 |
| 23 | `mutations.ts` 이벤트 기반 실시간 캐시 무효화 추가: 기존 `onSuccess` 캐시 무효화는 유지하되, `step:status` 이벤트 수신 시에도 `steps`/`tasks` 쿼리를 자동 무효화하여 백그라운드 상태 변경을 실시간 반영 (기존 `approve_step`/`reject_step`의 `onSuccess` 무효화는 이미 구현되어 있으므로 중복 작업 불필요) | S | 1 | #19 |

**검증**: `npm run build` + `cargo tauri dev`로 전체 플로우 수동 확인

## Task Overview

| # | Task 요약 | Size | Files |
|---|-----------|------|-------|
| 1 | Cargo.toml tokio features 추가 | S | 1 |
| 2 | process_manager.rs 생성 + services/mod.rs 등록 | S | 2 |
| 3 | AppError에 IO/Process/Cancelled 변형 추가 | S | 1 |
| 4 | ProviderKind enum dispatch + resolve_provider() | M | 2 |
| 5 | Provider 시그니처 맞춤 (stub) | S | 2 |
| 6 | lib.rs managed state 등록 | S | 1 |
| 7 | TaskRunner::run() 비동기 재구현 | L | 1 |
| 8 | Step 실행 로직 + Provider resolve | M | 2 |
| 9 | DB spawn_blocking 래핑 | S | 1 |
| 10 | run_task tokio::spawn + AppHandle + 에러 핸들러 | M | 1 |
| 11 | ClaudeCodeProvider 구현 + is_available() 검증 | L | 1 |
| 12 | CodexCliProvider 구현 + is_available() 검증 | M | 1 |
| 13 | 프로세스 그룹 + RunningProcesses 등록 | M | 2 |
| 14 | cancel_task: kill 먼저 -> 상태 전이 | M | 1 |
| 15 | ApprovalService 재구현 | M | 1 |
| 16 | TaskRunner Approval 분기 | S | 1 |
| 17 | approve_step Notify 연동 | M | 1 |
| 18 | reject_step 거절 시퀀스 (DB Failed -> Notify -> 재조회 -> Task Failed) | M | 1 |
| 19 | useTauriEvent.ts 훅 | S | 1 |
| 20 | uiStore terminalLogs (10K줄 링 버퍼) | S | 1 |
| 21 | TerminalPanel 구현 | M | 1 |
| 22 | DetailPanel 구현 | M | 1 |
| 23 | mutations.ts 이벤트 기반 실시간 무효화 | S | 1 |

## Verification Strategy

### 자동 검증 (매 Phase 완료 시)

```bash
cd src-tauri && cargo check
npm run build
```

### 수동 검증 (Phase 5 완료 후)

`cargo tauri dev` 실행 후:

1. Task 생성 -> `run_task` 호출 -> Step들이 순차 실행되며 상태 전이 확인
2. 실행 중 TerminalPanel에 stdout/stderr 실시간 출력 확인
3. Approval Step에서 Blocked 상태 -> 승인 버튼 표시 확인
4. 승인 클릭 -> 다음 Step 진행 확인
5. 거절 클릭 -> Task Failed 전이 확인
6. 실행 중 `cancel_task` -> 프로세스 종료 + Cancelled 상태 확인
7. Step 선택 전환 -> TerminalPanel 출력 필터링 확인

## Rollback Plan

- **Phase 1 실패**: 타입 정의만 변경했으므로 파일 단위 revert. 기존 stub 동작에 영향 없음.
- **Phase 2 실패**: TaskRunner 변경 revert. `run_task` 커맨드는 기존 stub(Queued 전이만)으로 복귀.
- **Phase 3 실패**: Provider 구현 revert -> stub body 복원. TaskRunner는 Phase 2 상태로 유지(stub Provider로 동작).
- **Phase 4 실패**: ApprovalService + 커맨드 변경 revert. 승인 없이 Step이 순차 진행되는 상태로 유지.
- **Phase 5 실패**: 프론트엔드 변경만 revert. 백엔드 엔진은 정상 동작 유지.

Phase 단위 커밋을 권장한다.

## Plan Review (2nd Review Cycle)

**Status: APPROVED**

**검토일**: 2026-03-09
**검토 대상**: plan.md (revised), context.md (revised), design.md (reference)
**교차 검증 소스 파일**: `src-tauri/src/providers/traits.rs`, `providers/mod.rs`, `commands/task.rs`, `commands/step.rs`, `services/task_runner.rs`, `models/task.rs`, `models/step.rs`, `error.rs`, `lib.rs`, `Cargo.toml`, `src/lib/store/uiStore.ts`, `src/lib/query/mutations.ts`

---

### 1차 리뷰 Finding 해결 확인

| # | 원래 Finding | 심각도 | 해결 여부 | 확인 근거 |
|---|-------------|--------|-----------|-----------|
| F1 | `ProviderTrait`을 `dyn` trait object로 사용 시 `async fn` object safety 문제 | Critical | ✅ 해결 | Plan Task #4에서 `ProviderKind` enum dispatch 패턴으로 전환. Context 문서에 `async-trait` 크레이트 불필요 명시. 현재 코드의 `ProviderTrait`(동기 시그니처)을 enum dispatch로 대체하는 구체적 경로가 명확함 |
| F2 | `RunningProcesses`의 `HashMap<String, Child>` 키 체계가 `cancel_task`에서 task_id 기반 조회 불가 | Critical | ✅ 해결 | Plan Task #2에서 `task_id -> HashMap<step_id, Child>` 2단계 구조로 변경. Task #14에서 `task_id`로 직접 프로세스 조회 명시 |
| F3 | `cancel_task`에서 상태 전이 후 프로세스 kill 시 Running Step을 찾을 수 없는 순서 문제 | Critical | ✅ 해결 | Task #14에서 "프로세스 kill **이후** `task.cancel()` 호출" 순서를 명시적으로 지정 |
| F4 | `reject_step` 시 TaskRunner에게 중단을 알리는 메커니즘 부재 | Major | ✅ 해결 | Task #18에서 구체적 시퀀스 명시: (1) DB에서 Step Failed 전이, (2) Notify로 TaskRunner 깨움, (3) TaskRunner가 DB 재조회, (4) Failed면 Task Failed 전이 및 루프 종료. Context 문서의 "거절 시퀀스" 섹션에 다이어그램 수준의 설명 포함 |
| F5 | `tokio::spawn` 시 `State<'_>` 라이프타임 문제 | Major | ✅ 해결 | Task #10에서 `AppHandle.clone()` 전달 후 내부에서 `app_handle.state::<T>()`로 재획득하는 패턴 명시. Context 문서의 Key Decisions에 근거 포함 |
| F6 | `tokio::spawn`된 태스크의 panic/에러 시 Task가 Running 상태에 영구 체류 | Major | ✅ 해결 | Task #10에서 "JoinHandle 결과를 모니터링하는 에러 핸들러 추가: panic/에러 발생 시 Task를 Failed로 전이하고 `step:status` 이벤트 발행 (catch-all)" 명시 |
| F7 | `AppError`와 별도 `EngineError` 간 변환 보일러플레이트 | Minor | ✅ 해결 | Task #3에서 기존 `AppError`에 직접 IO/Process/Cancelled 변형 추가. 별도 `EngineError` 제거 |
| F8 | `uiStore.ts`에 `selectedStepId` 중복 추가 가능성 | Minor | ✅ 해결 | Task #20에서 "`selectedStepId`는 이미 구현되어 있으므로 추가 불필요" 명시. 소스 확인 결과 `uiStore.ts` 14행에 이미 존재 |
| F9 | `mutations.ts`의 기존 `onSuccess` 캐시 무효화와 이벤트 기반 무효화 중복 | Minor | ✅ 해결 | Task #23에서 "기존 `onSuccess` 캐시 무효화는 유지하되" + "중복 작업 불필요" 명시. 소스 확인 결과 `useApproveStepMutation`, `useRejectStepMutation`에 이미 `onSuccess` 무효화 구현 (mutations.ts 47-68행) |
| F10 | `provider`가 `None`인 Step(Approval, Notes 등) 처리 누락 | Minor | ✅ 해결 | Task #4에서 "`provider`가 `None`인 Step은 provider 실행을 skip하는 분기를 명시", Task #8에서도 동일 분기 언급. `Step.provider`가 `Option<String>`인 것과 정합 (step.rs 29행) |
| F11 | Phase 2의 #7~#10 간 컴파일 에러 발생 가능성 경고 부재 | Note | ✅ 해결 | Phase 2 서두에 "**주의**: Task #7~#10은 함께 완료해야 `cargo check`가 통과한다" 주의문 추가 |
| F12 | `is_available()` 검증 시점 미명시 | Note | ✅ 해결 | Task #11에서 "**execute_step 호출 전 `is_available()` 검증 추가**" + 사용자 친화적 에러 메시지 명시. Task #12에서도 동일 패턴 적용 |
| F13 | 프론트엔드 로그 메모리 관리 미언급 | Note | ✅ 해결 | Task #20에서 "**최대 10,000줄 링 버퍼** 적용" 명시 |

---

### 신규 Finding

#### 💡 N1: 설계 문서와 Plan 간 `EngineError` 용어 불일치 (Note)

**위치**: `design.md` 섹션 4.1 (83행) vs `plan.md` Task #3, `context.md` Key Decisions

**내용**: 설계 문서의 TaskRunner 시그니처에 `Result<(), EngineError>`로 기술되어 있으나, Plan과 Context에서는 `AppError`를 직접 확장하기로 결정하여 `EngineError`가 존재하지 않는다. Plan/Context 내부는 일관적이므로 실행에 문제는 없지만, 구현자가 설계 문서를 참조할 때 혼란 가능성이 있다.

**권고**: 구현 시 TaskRunner 시그니처를 `Result<(), AppError>`로 작성하면 된다. 설계 문서는 의사결정 이전에 작성된 참조 문서이므로 별도 수정 불필요.

#### 🟡 N2: `cancel_task` 커맨드의 기존 Aggregate Root 패턴과 새 kill-first 순서의 정합성 (Minor)

**위치**: Plan Task #14, 현재 코드 `commands/task.rs` 64-84행

**내용**: 현재 `cancel_task`는 `task.cancel(&mut steps)`를 호출하여 Aggregate Root가 Task와 하위 Step 상태를 일괄 전환한 후, 개별적으로 DB에 저장한다. Task #14에서 "프로세스 kill **이후** `task.cancel()` 호출"로 순서를 변경하는데, kill 시점에 `RunningProcesses`에서 해당 task_id의 모든 Child를 순회하여 kill하면 되므로 Step 상태와 무관하게 동작한다.

그러나 kill과 `task.cancel()` 사이에 TaskRunner가 다음 Step을 이미 시작할 수 있는 극히 짧은 경쟁 조건(race condition)이 이론적으로 존재한다. RunningProcesses lock을 잡은 상태에서 kill + cancel을 원자적으로 수행하거나, TaskRunner 루프에서 Task 상태를 매 Step 시작 전 확인하는 가드를 추가하면 완전히 방지할 수 있다.

**권고**: Task #14 구현 시 RunningProcesses의 `Mutex` lock 범위 내에서 프로세스 kill 후 상태 전이 플래그를 설정하고, TaskRunner 루프에서 매 Step 시작 전 Task 상태를 재확인하는 가드 추가를 고려할 것.

#### 💡 N3: `process_manager.rs`에 `PendingApprovals` 타입을 함께 정의하는 응집도 고려 (Note)

**위치**: Plan Task #2

**내용**: Task #2에서 `RunningProcesses`와 `PendingApprovals` 타입을 모두 `process_manager.rs`에 정의한다고 명시되어 있다. `PendingApprovals`는 프로세스 관리보다는 승인 플로우에 가까운 관심사이므로 파일명과 내용의 의미적 불일치가 발생한다. 현재 규모에서는 문제 없으나, 향후 모듈이 커지면 `PendingApprovals`를 `approval.rs`로 이동하는 것이 자연스러울 수 있다.

**권고**: 현 단계에서는 Plan대로 진행하되, 파일 상단 주석으로 "Managed state 타입 정의 모듈"임을 명시하면 충분하다.

---

### 요약

13개 Finding이 모두 적절하게 해결되었음을 확인하였다. 특히 Critical 3건(enum dispatch, 2단계 키 구조, kill-first 순서)과 Major 3건(거절 시퀀스, AppHandle clone, catch-all 에러 핸들러)이 구체적이고 정확한 대응책으로 반영되었다.

교차 검증 결과, Plan의 기술적 가정이 실제 코드와 정합한다:
- `ProviderTrait`의 현재 동기 시그니처(traits.rs)를 enum dispatch로 대체하는 경로가 명확
- `Step.provider: Option<String>`(step.rs 29행)에 대한 None 분기 처리 포함
- `AppError`의 현재 4개 변형(error.rs)에 3개 추가하는 확장이 자연스러움
- `uiStore.ts`의 `selectedStepId`, `mutations.ts`의 `onSuccess` 무효화가 이미 존재함을 정확히 인지
- `Cargo.toml`에 tokio 의존성이 없어 Task #1에서 명시적 추가가 필요함

신규 Finding은 경미한 수준(Minor 1건, Note 2건)이며, 구현 단계에서 자연스럽게 처리 가능하다. **Plan을 승인(APPROVED)한다.**
