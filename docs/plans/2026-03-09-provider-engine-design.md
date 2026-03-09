# Provider 실행 엔진 설계

## 1. 문제 정의

현재 RunFrame의 Provider 실행 파이프라인은 전부 stub 상태다.

- `TaskRunner::run()`은 빈 `Ok(())`를 반환하며 Step을 실행하지 않는다.
- `ProviderTrait::execute_step()`은 동기 시그니처(`fn`)로, 외부 CLI 프로세스를 비동기로 실행할 수 없다.
- `ApprovalService::evaluate()`는 항상 `true`를 반환하며, 사용자 승인 대기 메커니즘이 없다.
- 프론트엔드의 `TerminalPanel`과 `DetailPanel`은 정적 placeholder다.

**필요한 것**: Task의 Step들을 순차 실행하면서, 외부 CLI 프로세스(claude-code, codex-cli)의 stdout/stderr를 실시간으로 프론트엔드에 스트리밍하고, Approval 타입 Step에서 사용자 승인을 대기할 수 있는 실행 엔진.

---

## 2. 선택한 접근 방식: A+C 하이브리드

### 근거

Option A의 `tokio::process::Command` + `app.emit()` 이벤트 스트리밍을 기반으로 하되, Option C의 구조적 장점 세 가지를 결합한다.

| 요소 | 출처 | 이유 |
|------|------|------|
| `tokio::process::Command`로 CLI 프로세스 생성 | A | Tauri 2가 이미 tokio 런타임을 내장하고 있어 추가 의존성 불필요 |
| `app.emit()`으로 프론트엔드 이벤트 전달 | A | Tauri 2 네이티브 API, 가장 단순한 경로 |
| 이중 이벤트 채널: `step:output` + `step:status` | C | 출력 스트림과 상태 전이를 분리하여 프론트엔드에서 독립적으로 처리 가능 |
| `Arc<Mutex<HashMap<String, Child>>>` 프로세스 관리 | C | 실행 중인 프로세스를 Tauri managed state로 추적하여 취소 가능 |
| `tokio::sync::Notify`로 승인 대기/재개 | C | 비동기 대기에 적합한 가벼운 동기화 프리미티브 |

### 기각된 대안

| 옵션 | 기각 이유 |
|------|-----------|
| **B: Tauri Channel API** | Tauri 2의 Channel API는 IPC 커맨드 응답 스트리밍용이라 이벤트 브로드캐스트 패턴에 부적합. 이벤트 소비자(TerminalPanel, DetailPanel)가 IPC 호출자와 다름 |
| **D: PTY 기반** | portable-pty 등 외부 크레이트 필요, 프로젝트 초기 단계에서 과도한 복잡도. PRD 범위 외 |
| **E: Actor 모델 (tokio mpsc)** | 내부 채널 계층이 하나 더 생기며, 현재 규모(Provider 2개, 단일 Task 순차 실행)에 과잉 설계 |

---

## 3. 범위와 제약

### 범위 내 (IN)

- TaskRunner가 Step들을 순차 실행
- Provider가 외부 CLI 프로세스를 생성하고 stdout/stderr를 이벤트로 스트리밍
- 실행 중인 프로세스를 추적하여 Task 취소 시 프로세스 kill
- Approval Step에서 Blocked 상태 전이 후 사용자 승인 대기
- TerminalPanel에서 실시간 출력 표시
- DetailPanel에서 Step 상태 반영 및 승인 UI 표시

### 범위 외 (OUT)

- 터미널 리사이즈, 드래그 리사이즈
- 멀티 윈도우
- PTY 기반 인터랙티브 터미널
- Step 병렬 실행
- Provider 런타임 설정 UI (API key 입력 등)
- 에러 토스트/알림 시스템

### 제약 사항

- 기존 DDD-Lite + Aggregate Root 패턴 유지 (Task가 하위 Step 상태 전이를 관장)
- Cargo.toml에 새로운 크레이트 추가 최소화 (tokio features는 Tauri 2가 이미 포함)
- 기존 `rusqlite` + `conn.lock()` DB 접근 패턴 유지

---

## 4. 아키텍처 개요

### 4.1 TaskRunner

현재 stub인 `TaskRunner::run()`을 비동기 오케스트레이터로 확장한다.

**책임**:
- DB에서 Task와 Steps를 로드
- Task 상태를 Running으로 전이
- Steps를 `order_index` 순으로 순차 실행
- 각 Step에 대해 Provider를 결정(resolve)하고 실행을 위임
- Step 완료 시 결과(outputs, logs)를 DB에 저장
- Approval Step에서 Blocked 전이 후 Notify 대기
- 모든 Step 완료 후 Task를 Done 또는 Failed로 전이

**시그니처 변경**: `fn run(_db, _task_id) -> Result<(), String>` → `async fn run(app_handle, db, running_processes, pending_approvals, task_id) -> Result<(), EngineError>`

**호출 시점**: `run_task` IPC 커맨드에서 `tokio::spawn`으로 백그라운드 실행. IPC 응답은 즉시 반환(Task 상태 Queued → Running 전이 확인 후).

### 4.2 ProviderTrait 재설계

현재 동기 시그니처를 비동기로 변경하고, AppHandle을 받아 이벤트를 직접 발행한다.

**현재**:
```
fn execute_step(&self, step: &Step) -> Result<String, String>
```

**변경 후 (개념적)**:
- 비동기 trait 메서드로 전환
- AppHandle을 인자로 받아 `step:output` 이벤트 발행
- 구조화된 결과(stdout 전문, stderr 전문, exit code)를 반환

**Provider별 동작**:
- `ClaudeCodeProvider`: `claude` CLI를 `tokio::process::Command`로 생성
- `CodexCliProvider`: `codex` CLI를 `tokio::process::Command`로 생성
- 두 Provider 모두 동일한 패턴: 프로세스 생성 → stdout/stderr 라인별 읽기 → `app.emit("step:output", payload)` → 완료 대기

### 4.3 프로세스 관리

**RunningProcesses**: `Arc<Mutex<HashMap<String, Child>>>`를 Tauri managed state로 등록.

- **생성 시**: Provider가 프로세스를 spawn한 직후, `step_id`를 키로 Child handle 삽입
- **완료 시**: 프로세스 종료 후 해당 항목 제거
- **취소 시**: `cancel_task` IPC에서 해당 Task의 Running Step들의 `step_id`로 Child를 조회하여 `kill()` 호출

이를 통해 기존 `Task::cancel()` Aggregate Root 로직(상태 전이)과 실제 프로세스 종료를 연동한다.

### 4.4 승인 플로우

**PendingApprovals**: `Arc<Mutex<HashMap<String, Arc<Notify>>>>`를 Tauri managed state로 등록.

**플로우**:
1. TaskRunner가 Approval 타입 Step을 만남
2. Step 상태를 Blocked로 전이, `step:status` 이벤트 발행
3. `Notify` 인스턴스 생성, `step_id`를 키로 PendingApprovals에 삽입
4. `notify.notified().await`로 대기
5. 프론트엔드에서 사용자가 승인 버튼 클릭 → `approve_step` IPC 호출
6. `approve_step` 핸들러가 PendingApprovals에서 해당 Notify를 조회, `notify_one()` 호출
7. TaskRunner가 깨어나 다음 Step으로 진행

**거절 시**: 별도 `reject_step` IPC를 통해 Step을 Failed로 전이하고, TaskRunner에게 중단을 알린다. (Notify 대신 상태 플래그 확인 또는 별도 채널 사용)

### 4.5 이벤트 설계

| 이벤트 이름 | Payload | 발행 시점 |
|------------|---------|-----------|
| `step:output` | `{ step_id, stream: "stdout" \| "stderr", line: string }` | Provider가 프로세스 출력 라인을 읽을 때마다 |
| `step:status` | `{ step_id, task_id, status, started_at?, ended_at? }` | Step 상태가 전이될 때 |

### 4.6 프론트엔드

**TerminalPanel**:
- `listen("step:output")`으로 출력 이벤트 수신
- `selectedStepId`(uiStore)로 필터링하여 현재 선택된 Step의 출력만 표시
- 로그 버퍼에 라인 추가, 자동 스크롤
- stdout과 stderr를 시각적으로 구분 (색상 차이)

**DetailPanel**:
- `listen("step:status")`로 상태 변경 이벤트 수신
- 상태 변경 시 TanStack Query 캐시 무효화로 최신 데이터 반영
- Step 상태가 Blocked일 때 승인/거절 버튼 표시
- 승인 버튼 클릭 → `approve_step` IPC 호출

**uiStore 확장**:
- `selectedStepId: string | null` — 현재 선택된 Step (이벤트 필터링 기준)
- `setSelectedStepId: (id: string | null) => void`

---

## 5. Pre-Mortem 분석

> "6개월 후 이 구현이 실패했다고 가정하고, 그 원인을 분석한다."

### Tiger (진짜 위험 — 반드시 대응 필요)

**T1: `conn.lock()` 동기 DB 접근이 tokio 런타임을 블로킹한다.**

현재 DB 접근은 `db.conn.lock().map_err(...)` 패턴으로 동기 Mutex를 사용한다. TaskRunner가 `tokio::spawn`으로 비동기 태스크에서 실행되면서 이 동기 lock을 잡으면, tokio 워커 스레드를 블로킹하여 다른 비동기 작업(이벤트 발행, IPC 처리)이 지연된다.

**대응**: TaskRunner 내 DB 작업을 `tokio::task::spawn_blocking` 또는 `block_in_place`로 감싸거나, 장기적으로 비동기 DB 접근(tokio Mutex 또는 연결 풀)으로 전환한다. 단, 현 단계에서는 DB 작업이 경량(단건 UPDATE)이므로 `spawn_blocking` 래핑으로 충분하다.

### Tiger (진짜 위험)

**T2: 프로세스 취소 시 좀비 프로세스 발생 가능성.**

`Child::kill()`은 자식 프로세스에 SIGKILL을 보내지만, 손자 프로세스(claude CLI가 spawn한 하위 프로세스)는 별도 프로세스 그룹에 있을 수 있다. 프로세스 그룹 단위 kill이 아니면 손자 프로세스가 잔류한다.

**대응**: 프로세스 생성 시 `process_group(0)` 등으로 새 프로세스 그룹을 설정하고, 취소 시 프로세스 그룹 단위로 signal을 보낸다. 구현 시 OS별 차이(macOS/Linux의 `killpg` vs Windows의 Job Object)를 고려한다.

### Paper Tiger (실제로는 낮은 위험)

**PT1: 이벤트 폭주로 프론트엔드 성능 저하.**

대량 출력(수천 줄/초)이 `step:output` 이벤트로 쏟아지면 React 렌더링이 느려질 수 있다. 그러나 실제 claude-code, codex-cli의 출력 속도는 LLM 응답 속도에 제한되어 초당 수십 줄 수준이다. 만약 문제가 되면 프론트엔드에서 requestAnimationFrame 기반 배치 렌더링으로 해결 가능하다.

### Elephant (모두가 알지만 말하지 않는 위험)

**E1: claude-code와 codex-cli의 CLI 인터페이스가 안정적이지 않다.**

두 Provider 모두 외부 CLI 도구에 의존하며, 이들의 출력 형식이나 인자 규격이 버전업에 따라 변경될 수 있다. 현재 설계에서 Provider는 CLI의 stdout/stderr를 그대로 스트리밍하므로 출력 파싱에는 영향이 적지만, CLI 호출 인자나 종료 코드 의미가 변경되면 Provider 구현을 수정해야 한다.

**대응**: Provider 구현 시 CLI 버전 확인 로직과 최소한의 인터페이스 계약(호출 인자, 종료 코드 의미)을 명시한다. `is_available()` 메서드에서 CLI 존재 여부와 버전 호환성을 검증한다.

---

## 6. 결정 확인

**A+C 하이브리드를 최종 접근 방식으로 확정한다.**

- Tauri 2 내장 tokio 런타임과 이벤트 시스템을 최대한 활용하여 추가 의존성을 최소화한다.
- 이중 이벤트 채널로 프론트엔드의 관심사 분리를 보장한다.
- Managed state 기반 프로세스 관리로 기존 cancel_task 로직과 자연스럽게 통합된다.
- Notify 기반 승인 플로우로 비동기 대기를 깔끔하게 구현한다.

---

## 7. 열린 질문

| # | 질문 | 맥락 |
|---|------|------|
| Q1 | Tauri 2의 `app.emit()` 페이로드 직렬화 성능이 고빈도 이벤트에 충분한가? | `step:output` 이벤트가 라인마다 발생. Pre-Mortem에서 Paper Tiger로 분류했으나, 실측 필요 |
| Q2 | 거절(reject) 플로우에서 Notify 대기 중인 TaskRunner에게 중단을 알리는 최선의 방법은? | `Notify` + 상태 플래그 조합 vs `tokio::sync::oneshot` 채널로 결과 전달 |
| Q3 | `tokio::process::Command`에서 프로세스 그룹 설정이 macOS와 Windows 모두에서 동작하는가? | 좀비 프로세스 방지를 위해 필요. `std::os::unix::process::CommandExt::process_group` 사용 시 Windows 대응 필요 |

---

## 8. 성공 기준

| # | 기준 | 검증 방법 |
|---|------|-----------|
| S1 | `run_task` IPC 호출 시 Task의 Step들이 `order_index` 순서로 실행된다 | 3개 이상의 Step을 가진 Task를 실행하여 순차 실행 확인 |
| S2 | 실행 중인 Step의 stdout/stderr가 TerminalPanel에 실시간으로 표시된다 | Provider가 CLI 프로세스를 실행하고, 출력이 1초 이내에 화면에 나타남 |
| S3 | Approval Step에서 Task가 Blocked 상태로 전이되고, 사용자 승인 후 다음 Step으로 진행된다 | Approval Step이 포함된 Task를 실행하여 Blocked → 승인 → 다음 Step 실행 확인 |
| S4 | `cancel_task` 호출 시 실행 중인 프로세스가 종료되고, Task/Step 상태가 Cancelled로 전이된다 | 실행 중 취소하여 프로세스 종료 및 상태 전이 확인 |
| S5 | 기존 Aggregate Root 패턴(Task::cancel 등)이 그대로 동작한다 | 기존 단위 테스트가 깨지지 않음 |

---

## 9. 연구 필요 사항

| # | 항목 | 이유 | 우선순위 |
|---|------|------|----------|
| R1 | Tauri 2 `app.emit()` vs `app.emit_to()` 사용 패턴 확인 | 특정 윈도우에만 이벤트를 보낼 필요가 있는지, 전역 emit으로 충분한지 확인 | 구현 전 |
| R2 | `tokio::process::Command`의 stdout piping + 라인별 읽기 패턴 | `BufReader::new(child.stdout).lines()` 패턴이 Tauri 2 컨텍스트에서 정상 동작하는지 확인 | 구현 전 |
| R3 | macOS에서 프로세스 그룹 kill 동작 검증 | `kill(-(pid), SIGTERM)` 패턴이 claude-code 하위 프로세스까지 정리하는지 확인 | 구현 시 |
