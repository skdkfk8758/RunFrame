# Runframe MVP Scaffolding Design

## Problem Statement

AI 코딩 에이전트(Claude Code, Codex CLI)를 프로젝트 단위 작업으로 실행하고,
승인·변경·테스트·기록을 추적하는 워크스페이스 "Runframe"의 MVP를 스캐폴딩한다.

현재 프로젝트는 빈 디렉토리이며, Tauri 2 + React + Rust 기반으로
도메인 모델, 폴더 구조, 상태 흐름, 명령 인터페이스, 최소 화면 뼈대를 stub 위주로 구현한다.

## Chosen Approach

**A (Layer-First) + C (cc-switch 참조형) 하이브리드**

### Rust 백엔드 아키텍처

```
src-tauri/src/
├── main.rs                    # 데스크톱 진입점
├── lib.rs                     # Tauri Builder 구성
├── error.rs                   # 공통 에러 타입
├── commands/                  # Tauri IPC 커맨드 (얇은 레이어)
│   ├── mod.rs
│   ├── task.rs                # Task CRUD + 실행
│   ├── step.rs                # Step 조회 + 승인/거부
│   ├── policy.rs              # Policy 목록 + 조회
│   ├── provider.rs            # Provider 상태 + 관리
│   └── project.rs             # 프로젝트 열기/최근 목록
├── services/                  # 비즈니스 로직
│   ├── mod.rs
│   ├── task_runner.rs         # Task 실행 오케스트레이션
│   └── approval.rs            # 승인 판정 로직
├── database/                  # 데이터 접근 계층
│   ├── mod.rs                 # Database 구조체 + 커넥션 관리
│   ├── schema.rs              # 테이블 정의
│   ├── migration.rs           # 마이그레이션 시스템
│   └── repository/            # Repository 구현체
│       ├── mod.rs
│       ├── task_repository.rs
│       ├── step_repository.rs
│       ├── policy_repository.rs
│       ├── project_repository.rs
│       └── approval_repository.rs
├── models/                    # 도메인 모델 (struct + Aggregate 불변량 + Repository trait)
│   ├── mod.rs
│   ├── task.rs                # Task Aggregate Root (cancel() 등 불변량 로직 포함, TaskRepository trait 정의)
│   ├── step.rs                # Step 엔티티 (StepRepository trait 정의)
│   ├── policy.rs              # Policy (PolicyRepository trait 정의)
│   ├── provider.rs
│   └── approval.rs            # ApprovalRecord (ApprovalRepository trait 정의)
└── providers/                 # Provider trait + 구현체
    ├── mod.rs
    ├── traits.rs              # Provider trait 정의
    ├── claude_code.rs         # Claude Code provider (stub)
    └── codex_cli.rs           # Codex CLI provider (stub)
```

### React 프론트엔드 아키텍처

```
src/
├── App.tsx                    # 루트 컴포넌트
├── main.tsx                   # React 진입점
├── components/                # UI 컴포넌트
│   ├── layout/
│   │   ├── TopBar.tsx
│   │   ├── Sidebar.tsx
│   │   ├── MainPanel.tsx
│   │   ├── DetailPanel.tsx
│   │   └── TerminalPanel.tsx
│   ├── task/
│   │   ├── TaskTimeline.tsx
│   │   ├── TaskCard.tsx
│   │   └── TaskCreateDialog.tsx
│   ├── step/
│   │   ├── StepList.tsx
│   │   ├── StepDetail.tsx
│   │   └── ApprovalDialog.tsx
│   └── common/
│       └── StatusBadge.tsx
├── hooks/                     # 비즈니스 로직 훅
│   ├── useTask.ts
│   ├── useStep.ts
│   └── useProject.ts
├── lib/
│   ├── api/                   # Tauri invoke 래퍼
│   │   ├── tasks.ts
│   │   ├── steps.ts
│   │   ├── policies.ts
│   │   ├── providers.ts
│   │   └── projects.ts
│   ├── query/                 # TanStack Query 설정
│   │   ├── queryClient.ts
│   │   ├── queries.ts
│   │   └── mutations.ts
│   └── store/                 # Zustand 스토어
│       └── uiStore.ts         # UI-only 상태 (선택된 패널, 사이드바 열림, 현재 선택된 task_id 등)
└── types/                     # TypeScript 타입 정의
    ├── task.ts
    ├── step.ts
    ├── policy.ts
    ├── provider.ts
    ├── project.ts
    └── approval.ts
```

### 기술 선택

| 영역 | 선택 | 근거 |
|------|------|------|
| 프레임워크 | Tauri 2 (latest stable) | PRD 요구사항 |
| 프론트엔드 | React 18 + TypeScript + Vite | cc-switch/opcode 검증, 생태계 |
| UI 라이브러리 | shadcn/ui + Tailwind CSS | cc-switch/opcode/codexia 공통 |
| 상태 관리 (UI) | Zustand | UI-only 상태 (선택된 패널, 사이드바, 현재 task_id). 경량, 멀티윈도우 확장 가능 |
| 상태 관리 (서버) | TanStack Query v5 | DB/서버 데이터 캐싱/뮤테이션. Zustand와 역할 분리: TanStack Query가 Task/Step 데이터 자체를, Zustand는 "어떤 Task를 보고 있는지" 같은 UI 상태만 관리 |
| DB | rusqlite (bundled) 직접 사용 | Repository 패턴, 마이그레이션 제어 |
| IPC | Commands (기본) + Events (알림) + Channels (터미널 스트리밍) | 공식 문서 권장 패턴 |
| 터미널 | xterm.js + portable-pty (이후 구현) | 검증된 조합 |
| Rust 상태 | tauri::State + std::sync::Mutex | 공식 권장 |

## Data Architecture

### SSOT: SQLite

모든 구조화된 데이터의 단일 진실 원천(Single Source of Truth)은 **SQLite**이다.

```
[사용자 액션] → [React UI] → [Tauri IPC] → [Commands] → [Services] → [Repository] → [SQLite]
                                                                                  ↑
                                                                              SSOT (쓰기/읽기)
```

SQLite에 저장되는 데이터:
- Task 정의, 상태, 실행 이력
- Step 단계별 상태, 입출력, 로그, 리스크 플래그
- Policy 실행 레시피 템플릿
- Provider 등록 정보, 상태
- ApprovalRecord 승인/거부 이력
- Project 경로, 최근 열기 이력

### 실행 기록 마크다운 Export (이후 구현)

SQLite 데이터를 Obsidian 호환 마크다운으로 단방향 export하는 기능을 이후 구현한다.

```
[SQLite] ──(단방향 export)──→ [.runframe/history/*.md]
   ↑                                ↓
 SSOT (쓰기/읽기)            읽기 전용 투영 (Obsidian, VS Code 등)
```

설계 원칙:
- **단방향**: SQLite → 마크다운. 마크다운 수정은 SQLite에 반영되지 않음
- **Obsidian 호환**: `[[wikilink]]`, 태그, YAML frontmatter 포맷 사용
- **외부 도구 비의존**: Obsidian CLI 등 외부 도구에 의존하지 않고, Rust에서 직접 마크다운 생성
- **선택적**: export는 사용자가 원할 때 실행하거나, 설정으로 자동 생성 활성화

Export 대상 (예정):
```
.runframe/history/
├── {project-name}/
│   ├── {task-title}/
│   │   ├── execution-log.md      # Step별 실행 로그, 타임스탬프
│   │   ├── decisions.md          # 승인/거부 이력, 근거
│   │   └── changes.md            # 변경 파일 목록, diff 요약
│   └── index.md                  # 프로젝트 작업 목록 + [[wikilink]]
```

이 기능은 MVP 스캐폴딩 범위에 포함되지 않으며, 실행 로직이 완성된 이후에 구현한다.

### Obsidian CLI를 채택하지 않는 이유

- 공식 CLI가 존재하지 않음 (커뮤니티 도구만 존재, 메인테이너 1인)
- 핵심 데이터 파이프라인을 외부 커뮤니티 도구에 의존하는 것은 리스크
- Obsidian vault = 마크다운 파일 폴더이므로, 직접 마크다운을 생성하면 Obsidian 호환성 확보 가능
- 비Obsidian 사용자도 동일하게 활용 가능 (VS Code, Logseq 등)

## Rationale

### 왜 Layer-First + cc-switch 하이브리드인가

1. **Tauri 처음 개발**: 공식 문서/커뮤니티와 구조가 일치해야 문제 해결이 쉬움
2. **cc-switch Repository 패턴**: Runframe의 Task/Step/Policy 모델과 1:1 대응
3. **rusqlite 직접 사용**: tauri-plugin-sql 대비 마이그레이션/트랜잭션 완전 제어. sea-query/sqlx 같은 쿼리 빌더는 MVP에서 불필요한 의존성 추가이므로 rusqlite의 raw SQL로 시작
4. **Feature-First는 아직 이름**: 도메인 경계가 확정된 후 리팩터해도 늦지 않음

### DDD-Lite 적용 근거

- **models/에 Aggregate 불변량 로직 집중**: Task가 Aggregate Root로서 하위 Step을 소유하고, `cancel()` 등 상태 전이 규칙을 Task 메서드로 강제한다. 비즈니스 규칙이 services/에 흩어지지 않고 모델에 응집된다.
- **Repository trait으로 테스트 가능성 확보**: 각 모델 파일 내에 Repository trait을 정의하고, database/repository/에서 rusqlite 구현체를 제공한다. 테스트 시 mock Repository로 교체 가능하다.
- **풀 DDD는 하지 않음**: Domain Event, Application Service 레이어 분리, Bounded Context 간 통신 등 풀 DDD 패턴은 MVP 규모에서 과잉이다. Aggregate + Repository trait 수준의 DDD-Lite만 적용한다.

### 왜 Hexagonal을 안 쓰는가

- Provider가 2개(Claude Code, Codex CLI)뿐인 MVP에서 Port/Adapter는 과잉
- Provider trait 하나면 충분. 나중에 필요하면 도입

## Rejected Alternatives

1. **Feature-First (B)**: 도메인 응집도는 높지만, Tauri command 등록이 분산되고 커뮤니티 사례 부족
2. **Hexagonal (D)**: Provider 교체 유연성은 최고이나, MVP에서 보일러플레이트 과다
3. **Flat Minimal (E)**: 초기 속도는 빠르지만, 500줄 넘으면 유지보수 급격히 어려워짐
4. **풀 DDD (Domain Event, Application Service 분리)**: Aggregate 불변량과 Repository trait은 채택하되, Domain Event 발행/구독, Application Service 레이어 분리, Bounded Context 간 통신 등은 MVP 규모에서 보일러플레이트 과다. 도메인 경계가 명확해진 후 필요 시 도입

## Domain Models

### Task

```
task_id: TEXT PRIMARY KEY (UUID)
project_id: TEXT NOT NULL
title: TEXT NOT NULL
objective: TEXT
selected_policy: TEXT NOT NULL
provider_binding: TEXT
status: TEXT NOT NULL DEFAULT 'draft'
  -- draft | queued | running | blocked | done | failed | cancelled
created_at: TEXT NOT NULL (ISO 8601)
updated_at: TEXT NOT NULL (ISO 8601)
```

### Step

```
step_id: TEXT PRIMARY KEY (UUID)
task_id: TEXT NOT NULL (FK → tasks)
type: TEXT NOT NULL
  -- inspect | plan | approval | implement | test | review | notes
provider: TEXT
status: TEXT NOT NULL DEFAULT 'pending'
  -- pending | running | blocked | done | failed | cancelled
order_index: INTEGER NOT NULL
started_at: TEXT
ended_at: TEXT
inputs: TEXT (JSON)
outputs: TEXT (JSON)
logs: TEXT
risk_flags: TEXT (JSON)
```

### Policy

```
policy_id: TEXT PRIMARY KEY
name: TEXT NOT NULL
description: TEXT
steps_template: TEXT NOT NULL (JSON)
  -- 정책이 정의하는 단계 목록과 순서
default_provider: TEXT
risk_rules: TEXT (JSON)
  -- 어떤 조건에서 승인 요청을 발생시킬지
```

### Provider

```
provider_id: TEXT PRIMARY KEY
name: TEXT NOT NULL
  -- claude-code | codex-cli
cli_command: TEXT NOT NULL
  -- claude | codex
supports_plan: BOOLEAN DEFAULT FALSE
supports_patch: BOOLEAN DEFAULT TRUE
supports_review: BOOLEAN DEFAULT FALSE
supports_long_run: BOOLEAN DEFAULT TRUE
status: TEXT DEFAULT 'available'
  -- available | unavailable | error
```

### Project

```
project_id: TEXT PRIMARY KEY (UUID)
name: TEXT NOT NULL
path: TEXT NOT NULL
last_opened_at: TEXT NOT NULL (ISO 8601)
```

### ApprovalRecord

```
approval_id: TEXT PRIMARY KEY (UUID)
step_id: TEXT NOT NULL (FK → steps)
trigger: TEXT NOT NULL
  -- plan_complete | risk_file | test_failure | deletion
action: TEXT NOT NULL
  -- approve | reject | retry (MVP 범위)
  -- edit_instruction, switch_provider는 이후 구현
comment: TEXT
created_at: TEXT NOT NULL (ISO 8601)
```

## State Flow

### Task 상태 전이

```
draft ──→ queued ──→ running ──→ done
  │         │          ↓          ↑
  │         │       blocked → (approve) → running
  │         │          ↓
  │         │       failed
  ↓         ↓          ↓
cancelled  cancelled  cancelled
```

- `cancel_task`는 `draft`, `queued`, `running`, `blocked`, `failed` 상태에서 호출 가능
- `done` 상태에서는 취소 불가

### Step 상태 전이

```
pending ──→ running ──→ done
  │            ↓          ↑
  │         blocked → (approve/retry) → running
  │            ↓
  │         failed
  ↓            ↓
cancelled   cancelled
```

- Task가 `cancelled`되면 하위의 `pending`/`running`/`blocked` Step은 모두 `cancelled`로 전환
- `done`/`failed` 상태의 Step은 상태를 유지 (이력 보존)

## IPC Command Interface (stub 범위)

### Task Commands
- `create_task(project_id, title, objective, policy_id) → Task`
- `list_tasks(project_id) → Vec<Task>`
- `get_task(task_id) → Task`
- `run_task(task_id) → Task`
- `cancel_task(task_id) → Task`

### Step Commands
- `list_steps(task_id) → Vec<Step>`
- `get_step(step_id) → Step`
- `approve_step(step_id, comment) → ApprovalRecord`
- `reject_step(step_id, comment) → ApprovalRecord`
- `retry_step(step_id) → Step`

### Policy Commands
- `list_policies() → Vec<Policy>`
- `get_policy(policy_id) → Policy`

### Provider Commands
- `list_providers() → Vec<Provider>`
- `get_provider_status(provider_id) → Provider`

### Project Commands
- `open_project(path) → Project`
- `list_recent_projects() → Vec<Project>`

## Scope and Constraints

### MVP 스캐폴딩에서 구현하는 것
- Tauri 2 프로젝트 초기화 (create-tauri-app)
- 위 폴더 구조 생성
- Rust 도메인 모델 (struct + serde)
- SQLite 스키마 + 마이그레이션 시스템
- Tauri IPC 커맨드 (시그니처 + stub 반환)
- React 레이아웃 뼈대 (TopBar, Sidebar, MainPanel, DetailPanel, TerminalPanel)
- Zustand UI 스토어 + TanStack Query 설정
- TypeScript 타입 정의

### MVP 스캐폴딩에서 구현하지 않는 것
- 실제 CLI 프로세스 spawn / PTY 연결
- xterm.js 터미널 렌더링
- Provider 실행 로직
- 승인 워크플로우 런타임
- 파일 변경 추적 / diff 표시
- 테스트 실행 통합
- 실행 기록 마크다운 export (SQLite → .runframe/history/*.md)

## Distribution (이후 구현)

MVP 스캐폴딩에서는 `cargo tauri dev`/`cargo tauri build` 로컬 빌드까지만 확인한다.
이후 구현 시 다음 방향을 따른다.

### 초기 설정 (MVP에서 올바르게 잡아야 하는 것)
- `tauri.conf.json`의 `identifier`: 역도메인 형식 (예: `com.runframe.app`)
- `tauri.conf.json`의 `version`: semver 형식 (초기 `0.1.0`)

### 이후 구현 예정
- **macOS 배포**: `.dmg`/`.app` 번들, Apple Developer ID 코드 서명
- **자동 업데이트**: `tauri-plugin-updater` 통합
- **CI/CD**: GitHub Actions로 멀티플랫폼 빌드 자동화
- **버전 관리**: conventional commits 기반 자동 버전 범핑

## Success Criteria

1. `cargo tauri dev`로 앱이 정상 실행된다
2. React UI에 5개 패널 레이아웃이 표시된다
3. Tauri IPC 커맨드가 stub 데이터를 반환한다
4. SQLite DB가 생성되고 스키마가 적용된다
5. 도메인 모델 타입이 Rust/TypeScript 양쪽에서 정의되어 있다

## Risks and Mitigations

| 리스크 | 유형 | 대응 |
|--------|------|------|
| rusqlite 마이그레이션 누적으로 Repository 비대화 | Tiger | 마이그레이션 버전 시스템 초기 구현 |
| PTY 스트리밍이 Layer 구조와 부조화 | Tiger | services/에 runner 모듈 별도 분리, Channel 직송 |
| Tauri command 증가로 commands/ God module화 | Paper Tiger | 도메인별 파일 분리로 관리 |
| stub 코드가 실제 구현 시 전면 재작성 | Elephant | 시그니처(타입, 인터페이스)를 정확하게 설계하여 내부만 교체 |
