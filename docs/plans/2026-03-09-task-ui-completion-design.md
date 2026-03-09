# Task UI Completion — 설계 문서

## Problem Statement

RunFrame의 백엔드(Rust)는 Task 실행/취소, Step 순차 실행, 승인 플로우를 완전히 구현하고 있다.
프론트엔드의 API 래퍼, React Hook, 개별 컴포넌트(StepList, ApprovalDialog 등)도 모두 준비되어 있다.
그러나 **UI에 이들을 연결하는 접착 코드가 없어서** 사용자가 Task를 실행/취소하거나 Step 목록을 볼 수 없다.

### 미연결 항목

1. **Task Run/Cancel UI 없음** — `useRunTask()`/`useCancelTask()` Hook 정의됨, UI 버튼 없음
2. **selectedTaskId 사용처 없음** — TaskCard 클릭 시 `setSelectedTaskId()` 호출되지만, 아무 컴포넌트도 소비하지 않음
3. **StepList.tsx** — 완성된 컴포넌트이지만 import되지 않음
4. **StepDetail.tsx** — 완성됨, 미사용 (DetailPanel의 StepDetailView가 동일 역할 수행 중)
5. **ApprovalDialog.tsx** — 완성됨, DetailPanel이 인라인 버튼으로 대체
6. **useRetryStep** — Hook 정의됨, UI 미연결

## Chosen Approach: A+B 하이브리드 (MainPanel 분할 + DetailPanel 확장)

### 핵심 아이디어

기존 5패널 레이아웃을 유지하면서, **MainPanel**과 **DetailPanel**의 역할을 확장한다.

- **MainPanel**: Task 목록 + 선택된 Task의 **StepList** + **Run/Cancel 버튼**
- **DetailPanel**: `selectedTaskId`면 Task 상세, `selectedStepId`면 Step 상세 (조건 분기)

### 레이아웃 구조

```
┌─────────────────────────────────────────────────────┐
│ TopBar                                              │
├────────┬──────────────────────┬─────────────────────┤
│        │ [+ New Task]         │                     │
│Sidebar │ TaskTimeline         │  DetailPanel        │
│        │ ── Task 선택 시 ──→  │  ┌ Task 상세 뷰    │
│        │ Run/Cancel 버튼      │  │ (title, status,  │
│        │ StepList             │  │  objective, etc.) │
│        │                      │  └ 또는 Step 상세   │
├────────┴──────────────────────┴─────────────────────┤
│ TerminalPanel                                       │
└─────────────────────────────────────────────────────┘
```

### 상태 우선순위 규칙

DetailPanel이 표시할 내용을 결정하는 규칙:

1. `selectedStepId`가 있으면 → **Step 상세** 표시 (기존 StepDetailView)
2. `selectedStepId`가 없고 `selectedTaskId`가 있으면 → **Task 상세** 표시 (신규)
3. 둘 다 없으면 → placeholder ("Select a task to view details")

Step을 선택 해제하면(Task의 StepList 영역 외부 클릭 등) Task 상세로 자동 복귀.
Task를 선택 해제하면 placeholder로 복귀.

### 수정 파일 (3개)

| 파일 | 변경 내용 |
|------|-----------|
| `src/components/layout/MainPanel.tsx` | Task 선택 시 하단에 Run/Cancel 버튼 + StepList 렌더링. `useRunTask()`, `useCancelTask()`, `useStepList()` 연결. StepList의 `onSelect`에서 `setSelectedStepId()` 호출 |
| `src/components/layout/DetailPanel.tsx` | `selectedTaskId` 소비 추가. Task 상세 뷰(TaskDetailView) 신규 추가. 상태 우선순위 규칙에 따라 Task/Step 분기 |
| `src/lib/store/uiStore.ts` | `setSelectedTaskId` 호출 시 `selectedStepId`를 `null`로 초기화 (Task 전환 시 이전 Step 선택 해제) |

### 기존 컴포넌트 처리

| 컴포넌트 | 처리 |
|----------|------|
| `StepList.tsx` | MainPanel에서 import하여 사용 |
| `StepDetail.tsx` | 미사용 유지 — DetailPanel의 StepDetailView가 동일+더 풍부한 역할 수행 중 |
| `ApprovalDialog.tsx` | 미사용 유지 — DetailPanel의 인라인 승인 버튼이 더 간결. 추후 코멘트 입력 필요 시 교체 가능 |

### MainPanel 변경 상세

Task 선택 시 (selectedTaskId가 있을 때):

```
┌──────────────────────────┐
│ [+ New Task]       Tasks │  ← 기존
├──── MainPanel ───────────┤
│ TaskCard (task1) ✓ 선택  │  ← 기존 TaskTimeline (선택 하이라이트 추가)
│ TaskCard (task2)         │
├──────────────────────────┤
│ ▶ Run  ■ Cancel   status │  ← 신규: 상태에 따라 버튼 활성/비활성
├──────────────────────────┤
│ Steps                    │  ← 신규: StepList 컴포넌트 (max-h + overflow-auto)
│ 1. CodeGeneration  Done  │     Steps가 0개면 "No steps for this task." 표시
│ 2. Approval      Blocked │
│ 3. Review        Pending │
└──────────────────────────┘
```

> **참고**: TaskTimeline, TaskCard, StepList는 MainPanel.tsx 내에서 조합되는 자식 컴포넌트.
> TaskDetailView는 DetailPanel.tsx 내부 로컬 함수로 정의.

Run/Cancel 버튼 활성화 규칙:

| Task 상태 | Run | Cancel |
|-----------|-----|--------|
| Draft | ✅ 활성 | ❌ 비활성 |
| Queued | ❌ 비활성 | ✅ 활성 |
| Running | ❌ 비활성 | ✅ 활성 |
| Blocked | ❌ 비활성 | ✅ 활성 |
| Done / Failed / Cancelled | ❌ 비활성 | ❌ 비활성 |

### DetailPanel 변경 상세

Task 상세 뷰 (TaskDetailView) 표시 항목:

- Task title, status (StatusBadge)
- Objective (있으면)
- Policy binding
- Provider binding (있으면)
- Created/Updated timestamps

### uiStore 변경 상세

`setSelectedTaskId` 호출 시 사이드이펙트:
- `selectedStepId`를 `null`로 초기화
- 이유: Task를 전환하면 이전 Task의 Step 선택이 무의미

## Rejected Alternatives

| 옵션 | 이유 |
|------|------|
| C. 전용 TaskView 패널 | 6패널로 확장 시 좁은 화면에서 사용 불가. 레이아웃 변경 부담 |
| D. 모달 기반 | Task 실행 중 터미널 로그를 볼 수 없음. 실시간 모니터링 불가 |
| E. Sidebar 드릴다운 | Sidebar 폭 제한, 리팩토링 범위 과다 |

## Scope and Constraints

### In Scope
- MainPanel에 StepList + Run/Cancel 연결
- DetailPanel에 Task 상세 뷰 추가
- uiStore에 Task 전환 시 Step 선택 초기화 로직
- 기존 useRunTask/useCancelTask/useStepList Hook 연결

### Out of Scope
- 백엔드 변경 (없음)
- 새 컴포넌트 파일 생성 (없음 — TaskDetailView는 DetailPanel.tsx 내부 로컬 함수로 정의)
- useRetryStep UI (별도 작업으로 분리)
- ApprovalDialog 교체 (현재 인라인 버튼으로 충분)

## Pre-Mortem (Tigers)

| # | 리스크 | 유형 | 대응 전략 |
|---|--------|------|----------|
| T1 | MainPanel이 Task 목록 + StepList로 세로 길어져 스크롤 밖 밀림 | Paper Tiger | StepList에 max-height + overflow-auto 적용 |
| T2 | DetailPanel Task↔Step 전환 시 맥락 혼란 | Paper Tiger | 상태 우선순위 규칙 명확화 + Step 선택 해제 시 Task로 자동 복귀 |
| T3 | selectedTaskId와 selectedStepId 동시 존재 시 우선순위 혼란 | Tiger | 규칙: Step > Task > placeholder. setSelectedTaskId 시 Step 초기화 |
| E1 | StepDetail.tsx 미사용이 향후 혼란 초래 | Elephant | 코드 정리 시 삭제 후보로 기록. 현재는 미사용 유지 |

## Success Criteria

1. Task 클릭 → MainPanel에 StepList + Run/Cancel 버튼 표시
2. Task 클릭 → DetailPanel에 Task 상세 표시
3. Step 클릭 → DetailPanel이 Step 상세로 전환
4. Run 버튼 → Task 실행 시작, `step:status` Tauri 이벤트 + 쿼리 무효화로 상태 실시간 반영
5. Cancel 버튼 → Task 취소, 프로세스 종료 확인 (상태가 Cancelled로 전이)
6. Task 전환 → 이전 Step 선택 초기화
7. `npm run build` 성공 (타입 에러 없음)
8. `cargo tauri dev`로 전체 플로우 수동 검증 통과
