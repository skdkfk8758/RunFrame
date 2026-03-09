# MVP Scaffolding -- Strategic Plan

## Overview

빈 디렉토리에서 Tauri 2 + React + TypeScript + Rust 기반의 "Runframe" 앱을 스캐폴딩한다.
AI 코딩 에이전트(Claude Code, Codex CLI)의 작업 실행/승인/추적 워크스페이스의 뼈대를 만드는 것이 목표이며,
도메인 모델, 폴더 구조, IPC 인터페이스, DB 스키마, UI 레이아웃을 stub 위주로 구현한다.
실제 실행 로직은 포함하지 않는다.

## Architecture Impact

### 새로 생성할 파일 (전체 목록)

**Rust 백엔드 (~25개 파일)**
- `src-tauri/src/main.rs`, `lib.rs`
- `src-tauri/src/commands/` -- mod.rs, task.rs, step.rs, policy.rs, provider.rs, project.rs
- `src-tauri/src/services/` -- mod.rs, task_runner.rs, approval.rs
- `src-tauri/src/database/` -- mod.rs, schema.rs, migration.rs
- `src-tauri/src/database/repository/` -- mod.rs, task_repository.rs, step_repository.rs, policy_repository.rs, project_repository.rs, approval_repository.rs
- `src-tauri/src/error.rs`
- `src-tauri/src/models/` -- mod.rs, task.rs, step.rs, policy.rs, provider.rs, approval.rs
- `src-tauri/src/providers/` -- mod.rs, traits.rs, claude_code.rs, codex_cli.rs

**React 프론트엔드 (~25개 파일)**
- `src/main.tsx`, `src/App.tsx`
- `src/components/layout/` -- TopBar.tsx, Sidebar.tsx, MainPanel.tsx, DetailPanel.tsx, TerminalPanel.tsx
- `src/components/task/` -- TaskTimeline.tsx, TaskCard.tsx, TaskCreateDialog.tsx
- `src/components/step/` -- StepList.tsx, StepDetail.tsx, ApprovalDialog.tsx
- `src/components/common/` -- StatusBadge.tsx
- `src/hooks/` -- useTask.ts, useStep.ts, useProject.ts
- `src/lib/api/` -- tasks.ts, steps.ts, policies.ts, providers.ts, projects.ts
- `src/lib/query/` -- queryClient.ts, queries.ts, mutations.ts
- `src/lib/store/` -- uiStore.ts
- `src/types/` -- task.ts, step.ts, policy.ts, provider.ts, approval.ts, project.ts

**설정 파일**
- `src-tauri/Cargo.toml` (rusqlite, serde, serde_json, uuid, chrono, tauri)
- `src-tauri/tauri.conf.json`
- `src-tauri/capabilities/default.json` (IPC 커맨드 접근 권한 설정)
- `package.json` (react, @tanstack/react-query, zustand, @tauri-apps/api 등)
- `tsconfig.json`, `vite.config.ts`, `tailwind.config.ts`, `postcss.config.js`

### 의존성

**Rust (Cargo.toml)**
- tauri (features: 기본)
- rusqlite (features: bundled)
- serde, serde_json
- uuid (features: v4)
- chrono (features: serde)
- thiserror

**Node (package.json)**
- react, react-dom
- @tauri-apps/api
- @tanstack/react-query (v5)
- zustand
- tailwindcss, postcss, autoprefixer
- shadcn/ui 관련 (class-variance-authority, clsx, tailwind-merge, lucide-react)
- typescript, vite, @vitejs/plugin-react

## Implementation Strategy

### 권장 구현 순서

Phase 1 (프로젝트 초기화) -> Phase 2 (Rust 도메인) -> Phase 3 (DB 계층) -> Phase 4 (IPC 계층) -> Phase 5 (프론트엔드 기반) -> Phase 6 (UI 컴포넌트)

각 Phase는 독립적으로 빌드/검증 가능하다.

### 리스크 영역과 대응

| 리스크 | 대응 |
|--------|------|
| create-tauri-app 템플릿이 변경될 수 있음 | 최신 stable 버전 고정, 생성 후 즉시 빌드 확인 |
| rusqlite bundled 컴파일 시간 | 첫 빌드에서만 느림, 이후 캐시 |
| Rust-TS 타입 불일치 | 모델 정의 시 양쪽 동시 작성 |
| shadcn/ui 초기 설정 복잡도 | Tailwind 먼저 설정/확인 후 shadcn init 별도 단계로 분리 |
| Tauri 2 capabilities 권한 누락 | IPC 커맨드 등록 직후 capabilities/default.json에 권한 추가 |

### Phase 구분

- **Phase 1**: Tauri 2 프로젝트 생성 + 빌드 확인
- **Phase 2**: Rust 도메인 모델 (models/) + Provider trait
- **Phase 3**: DB 계층 (database/ + repository/) + 스키마 + 마이그레이션
- **Phase 4**: IPC 커맨드 (commands/) + 서비스 stub (services/)
- **Phase 5**: 프론트엔드 기반 (타입, API 래퍼, 상태 관리)
- **Phase 6**: UI 컴포넌트 (레이아웃 + Task/Step 컴포넌트)

## Task Overview

Task 크기 기준: S (5분 미만, 1-2파일) / M (5-15분, 2-3파일) / L (15-30분, 4-5파일)

| # | Phase | Task | Size | Files | Dependencies |
|---|-------|------|------|-------|-------------|
| 1 | 1 | `create-tauri-app`으로 Tauri 2 + React + TS 프로젝트 생성 | M | ~10 | none |
| 2 | 1 | Cargo.toml에 rusqlite, serde, uuid, chrono, thiserror 추가 | S | 1 | Task 1 |
| 3 | 1 | package.json에 @tanstack/react-query, zustand 추가 | S | 1 | Task 1 |
| 4 | 1 | Tailwind CSS 설정 및 빌드 확인 (tailwind.config.ts, postcss.config.js, globals.css) | S | 3 | Task 3 |
| 5 | 1 | shadcn/ui init + 경로 alias 설정 (components.json, tsconfig paths, vite resolve.alias, utils.ts) | M | 5 | Task 4 |
| 6 | 1 | `.gitignore`에 SQLite 패턴 추가 + `cargo tauri dev` 빌드 성공 확인 | S | 1 | Task 2, 5 |
| 7 | 2 | models/mod.rs + models/task.rs (Task struct, TaskStatus enum) | S | 2 | Task 6 |
| 8 | 2 | models/step.rs (Step struct, StepType, StepStatus enum) | M | 1 | Task 7 |
| 9 | 2 | models/policy.rs (Policy struct) | S | 1 | Task 7 |
| 10 | 2 | models/provider.rs (Provider struct, ProviderStatus enum) | S | 1 | Task 7 |
| 11 | 2 | models/approval.rs (ApprovalRecord, ApprovalTrigger, ApprovalAction enum) | S | 1 | Task 7 |
| 12 | 2 | providers/traits.rs (Provider trait 정의) + providers/mod.rs | M | 2 | Task 10 |
| 13 | 2 | providers/claude_code.rs + codex_cli.rs (stub 구현) | M | 2 | Task 12 |
| 14 | 3 | database/mod.rs (Database struct, 커넥션 관리) + lib.rs에 `Builder::setup()` 내 State 등록. Tauri 2의 `Manager::path()` API로 DB 경로 결정 | M | 2 | Task 6 |
| 15 | 3 | error.rs (AppError enum, thiserror 기반 + `impl From<AppError> for String`) | S | 1 | Task 6 |
| 16 | 3 | database/schema.rs (CREATE TABLE SQL 정의 -- tasks, steps, policies, providers, projects, approval_records 6개 테이블) | M | 1 | Task 7, 8, 9, 10, 11 |
| 17 | 3 | database/migration.rs (버전 기반 마이그레이션 시스템) | M | 1 | Task 14, 16 |
| 18 | 3 | database/repository/task_repository.rs (CRUD stub -- insert, list, get, update_status) + repository/mod.rs | M | 2 | Task 14, 16 |
| 19 | 3 | database/repository/step_repository.rs (CRUD stub) | M | 1 | Task 18 |
| 20 | 3 | database/repository/approval_repository.rs (insert, list_by_step stub) | S | 1 | Task 18 |
| 21 | 3 | database/repository/policy_repository.rs + project_repository.rs | M | 2 | Task 18 |
| 22 | 4 | commands/task.rs (5개 IPC 커맨드 시그니처 + stub) | M | 1 | Task 14, 15, 18 |
| 23 | 4 | commands/step.rs (5개 IPC 커맨드 stub -- approve_step/reject_step은 ApprovalRecord 반환) | M | 1 | Task 19, 20 |
| 24 | 4 | commands/policy.rs + provider.rs + project.rs + commands/mod.rs | L | 4 | Task 21 |
| 25 | 4 | services/mod.rs + task_runner.rs + approval.rs (stub) | M | 3 | Task 22, 23 |
| 26 | 4 | lib.rs에 모든 커맨드 등록 (.invoke_handler 추가) | S | 1 | Task 22, 23, 24, 25 |
| 27 | 4 | src-tauri/capabilities/default.json에 모든 커스텀 IPC 커맨드 권한 등록 | S | 1 | Task 26 |
| 28 | 5 | src/types/ -- task.ts, step.ts, policy.ts, provider.ts, approval.ts, project.ts (TS 타입 정의) | M | 6 | Phase 2 전체 |
| 29 | 5 | src/lib/api/ -- tasks.ts, steps.ts, policies.ts, providers.ts, projects.ts | M | 5 | Task 28 |
| 30 | 5 | src/lib/query/ -- queryClient.ts, queries.ts, mutations.ts | M | 3 | Task 29 |
| 31 | 5 | src/lib/store/uiStore.ts (Zustand UI 스토어) | S | 1 | Task 3 |
| 32 | 5 | src/hooks/ -- useTask.ts, useStep.ts, useProject.ts | M | 3 | Task 30, 31 |
| 33 | 6 | 레이아웃 쉘(App.tsx Grid 구조) + TopBar + Sidebar | M | 3 | Task 32 |
| 34 | 6 | MainPanel + DetailPanel + TerminalPanel | M | 3 | Task 33 |
| 35 | 6 | src/components/task/ -- TaskTimeline, TaskCard, TaskCreateDialog | M | 3 | Task 33 |
| 36 | 6 | src/components/step/ -- StepList, StepDetail, ApprovalDialog | M | 3 | Task 33 |
| 37 | 6 | src/components/common/StatusBadge.tsx | S | 1 | Task 33 |
| 38 | 6 | src/main.tsx QueryClientProvider 설정 + App.tsx에 레이아웃 조합 | M | 2 | Task 34, 35, 36, 37 |
| 39 | 6 | 전체 빌드 + stub IPC 호출 확인 | S | 0 | Task 38 |

### 배포 초기 설정 (Phase 1에서 확인)
- `tauri.conf.json`의 `identifier`를 역도메인 형식으로 설정 (예: `com.runframe.app`)
- `tauri.conf.json`의 `version`을 `0.1.0`으로 설정

## Verification Strategy

### Phase별 검증

| Phase | 검증 방법 |
|-------|----------|
| 1 | `cargo tauri dev` 실행, 빈 React 앱 표시 확인. `.gitignore`에 `*.db`, `*.db-journal`, `*.db-wal` 포함 확인 |
| 2 | `cargo check` -- 모든 모델 컴파일 확인 |
| 3 | `cargo check` + `cargo tauri dev`로 앱 시작 시 SQLite DB 파일 생성 확인 (Task 14에서 lib.rs State 등록 포함) |
| 4 | DevTools 콘솔에서 `invoke('list_tasks', ...)` 호출, stub 데이터 반환 확인. capabilities 권한 정상 동작 확인 |
| 5 | TypeScript 컴파일 에러 없음 확인 (`npm run build`) |
| 6 | UI 5개 패널 레이아웃 렌더링 확인 |

### 통합 검증 (최종)

1. `cargo tauri dev`로 앱 실행
2. 5개 패널 레이아웃 표시 확인
3. 개발자 도구에서 IPC 커맨드 호출 --> stub 데이터 반환 확인 (capabilities 권한 거부 없음)
4. SQLite DB 파일이 앱 데이터 디렉토리에 생성됨 확인
5. Rust/TypeScript 양쪽 타입 정의가 일치하는지 수동 대조 (6개 도메인 모델 전체)

## Rollback Plan

- **Phase 1 실패**: `create-tauri-app` 재실행. 프로젝트 디렉토리 삭제 후 재생성.
- **Phase 2-4 실패**: git에서 해당 Phase 커밋 revert. Rust 모듈은 독립적이므로 개별 revert 가능.
- **Phase 5-6 실패**: 프론트엔드 코드만 revert. Rust 백엔드는 독립적으로 동작.
- **전체 실패**: git init 상태로 reset. 빈 프로젝트이므로 손실 없음.

각 Phase는 독립적으로 revert 가능하도록 Phase 단위 커밋을 권장한다.

## Plan Review (2nd Cycle)

### Status: APPROVED

### Steel-Man

이 플랜은 빈 디렉토리에서 Tauri 2 + React + Rust 앱의 전체 뼈대를 세우는 스캐폴딩 작업으로, 실제 비즈니스 로직 없이 타입/인터페이스/구조만 stub으로 구현한다. 이 접근법이 강력한 이유는 다음과 같다:

1. **시그니처-우선 설계**: stub이라도 IPC 커맨드의 입출력 타입을 정확하게 정의함으로써, 이후 구현 시 내부 로직만 교체하면 되는 안정적인 계약을 선(先)확립한다.
2. **Phase 단위 독립 검증**: 6개 Phase 각각이 `cargo check` 또는 `cargo tauri dev`로 독립적으로 빌드/검증 가능하여, 실패 지점 격리와 롤백이 용이하다.
3. **cc-switch 참조형 Repository 패턴**: 검증된 프로젝트의 패턴을 차용하면서도 MVP 규모에 맞게 registry 같은 과잉 추상화를 배제하여 복잡도를 적절히 통제한다.

### 이전 리뷰 Finding 해결 상태

| # | 이전 Finding | 해결 여부 | 근거 |
|---|-------------|----------|------|
| 1 | Tauri 2 capabilities 설정 누락 | 해결 | Task 27 신설 (`capabilities/default.json`에 IPC 권한 등록). Architecture Impact에 `capabilities/default.json` 파일 명시. Context 문서에 Capabilities 섹션 추가. 리스크 테이블에 대응 항목 추가 |
| 2 | Tauri 2 path API 변경 미반영 | 해결 | Task 14 설명에 `Manager::path()` API 명시. Context 문서에 `app_handle.path().app_data_dir()` 사용법과 v1 API 제거 사실 기술 |
| 3 | Task 4 크기 조정 | 해결 | 기존 L(5파일)에서 shadcn/ui 분리 후 Task 4는 S(3파일, Tailwind만), Task 5는 M(5파일, shadcn/ui)로 분할 |
| 4 | Database State 등록과 lib.rs 책임 경계 | 해결 | Task 14에서 `Builder::setup()` 내 State 등록 명시. Task 26은 커맨드 등록만 담당. Context 문서에 Phase 3/Phase 4 책임 분리 기술 |
| 5 | approval.ts 타입 누락 | 해결 | `src/types/` 목록에 `approval.ts` 추가 (plan 34행). Task 28에 6개 타입 파일 명시 |
| 6 | approval_repository.rs Repository 누락 | 해결 | Task 20 신설 (`approval_repository.rs`, insert + list_by_step stub). Architecture Impact에 `repository/approval_repository.rs` 추가 |
| 7 | project.ts 누락 | 해결 | `src/types/` 목록에 `project.ts` 추가 (plan 34행). Task 28에 포함 |
| 8 | error.rs 위치 명시 | 해결 | Architecture Impact에 `src-tauri/src/error.rs` 명시. Task 15에서 `AppError` + `thiserror` + `impl From<AppError> for String` 기술. Context 문서에 에러 처리 전략 기술 |
| 9 | .gitignore SQLite 패턴 | 해결 | Task 6에 `.gitignore`에 SQLite 패턴 추가 명시. Phase 1 검증에 `*.db`, `*.db-journal`, `*.db-wal` 포함 확인 추가 |

모든 9개 이전 리뷰 Finding이 해결되었음을 확인한다.

### Findings

| # | Severity | Vector | Area | Issue | Counter-Proposal |
|---|----------|--------|------|-------|-----------------|
| 1 | [Minor] | C | Design-Plan 정합성 | 설계 문서의 `src/types/` 트리(design 96-100행)에는 `approval.ts`와 `project.ts`가 여전히 누락되어 있다. 플랜에는 정확히 포함되어 있으나, 설계 문서와 플랜 사이에 불일치가 존재한다. 구현 시 설계 문서를 참조하면 혼란 가능 | 설계 문서의 프론트엔드 트리에 `approval.ts`, `project.ts` 2개 파일을 추가하여 동기화. 구현 전 또는 구현 완료 후 설계 문서 업데이트 |
| 2 | [Minor] | C | Design-Plan 정합성 | 설계 문서의 Rust 백엔드 트리(design 36-41행)의 repository/ 디렉토리에 `approval_repository.rs`가 누락되어 있다. 플랜에는 Task 20으로 정확히 포함되어 있으나 설계 문서와 불일치 | 설계 문서의 repository/ 트리에 `approval_repository.rs` 추가 |
| 3 | [Minor] | B | Task 24 크기 | Task 24 (commands/policy.rs + provider.rs + project.rs + mod.rs)는 L(4파일)로 Phase 4에서 가장 크다. 각 파일이 2-3개 IPC 커맨드 stub이므로 실제 작업량은 관리 가능하지만, 4파일을 한 Task에서 다루면 커밋 단위가 커진다 | 현재 크기로 진행 가능. 단, 구현 시 commands/mod.rs를 마지막에 작성하여 컴파일 에러 범위를 축소할 것을 권고 |
| 4 | [Note] | A | Verification | Phase 4 검증에서 "DevTools 콘솔에서 invoke 호출"은 Tauri 2에서 `@tauri-apps/api`의 `invoke`를 window 전역에 노출하지 않으므로, 콘솔에서 직접 호출이 어려울 수 있다. React 컴포넌트 내에서 호출하거나 임시 버튼을 만들어야 한다 | Phase 5-6 이전에 Phase 4를 검증하려면 `src/App.tsx`에 임시 invoke 호출 코드를 넣고 콘솔 출력으로 확인하는 방법을 검증 전략에 명시. 또는 Phase 5 완료 후 통합 검증으로 대체 |
| 5 | [Note] | A | Context 문서 | Tauri 2의 `invoke` 에러 처리에서 `Result<T, String>` 대신 Tauri 2 공식 권장인 `Result<T, tauri::Error>` 또는 커스텀 에러에 `impl serde::Serialize`를 사용하는 방식도 가능하다. `From<AppError> for String` 방식은 동작하지만, Tauri 2에서는 에러 타입에 `Serialize`를 구현하는 것이 더 구조화된 에러 정보를 프론트엔드에 전달할 수 있다 | MVP stub에서는 `From<AppError> for String` 방식으로 충분. 이후 실제 에러 처리 구현 시 `Serialize` 기반 구조화된 에러 전달 방식으로 전환 검토 |
| 6 | [Note] | B | Task 14 | Database 초기화 실패 시(디스크 부족, 권한 문제 등) `Builder::setup()` 내에서의 에러 처리 전략이 명시되지 않았다. `setup()` 클로저에서 에러 반환 시 앱이 시작되지 않는데, 사용자에게 어떤 피드백을 줄지 정의되지 않음 | MVP stub에서는 `expect()` 또는 `unwrap()`으로 패닉해도 무방. 단, Task 14 구현 시 주석으로 "프로덕션에서는 에러 다이얼로그 표시 필요" 정도의 TODO를 남길 것을 권고 |

### Alternative Approaches

현재 플랜의 접근 방식은 적절하다. 고려할 수 있는 대안은 다음과 같다:

1. **specta/ts-rs를 사용한 자동 타입 생성**: Rust struct에서 TypeScript 타입을 자동 생성하면 Task 28의 수동 동기화 리스크를 제거할 수 있다. 다만 MVP 스캐폴딩에서 추가 의존성은 과잉이며, Context 문서(Open Questions #4)에서 이미 이후 도입을 검토하겠다고 기술하고 있으므로 현재 결정은 타당하다.

2. **Tauri 2의 plugin 시스템으로 DB 계층 분리**: `tauri-plugin-*` 형태로 DB 계층을 플러그인으로 분리하면 테스트/재사용성이 높아진다. 그러나 MVP에서는 State 직접 관리가 더 단순하며, 플러그인 전환은 이후 리팩터링에서 가능하다.

### Research Findings

- **Tauri 2 capabilities**: `src-tauri/capabilities/default.json`에 커스텀 커맨드를 등록하는 방식은 Tauri 2 공식 문서와 일치한다. 권한 형식은 `"permissions": ["core:default", "app:default", {"identifier": "custom-commands", "allow": [{"cmd": "list_tasks"}, ...]}]` 형태이다. 플랜의 Task 27에서 이를 다루고 있다.
- **Tauri 2 Manager::path()**: `app_handle.path().app_data_dir()`는 Tauri 2 정식 API이다. 반환 타입은 `Result<PathBuf>`이며, Context 문서의 기술과 일치한다.
- **rusqlite + Mutex**: `tauri::State<Database>` 패턴에서 `Mutex<Connection>`은 Tauri 공식 가이드의 권장 패턴이다. MVP 단일 윈도우 시나리오에서 적절하다.

### Summary

2차 리뷰 결과, 1차 리뷰에서 제기한 9개 Finding이 모두 플랜 및 Context 문서에 반영되었음을 확인하였다. 특히 Tauri 2 capabilities 전용 Task(27), approval_repository.rs Task(20), 프론트엔드 타입 파일 보완(approval.ts, project.ts), DB State 등록과 커맨드 등록의 책임 분리(Task 14 vs Task 26), Tauri 2 path API 변경사항 반영이 정확하게 이루어졌다.

남아 있는 Finding은 설계 문서와 플랜 간 트리 구조 불일치(Minor 2건), Task 크기 권고(Minor 1건), 참고 사항(Note 3건)이며, 모두 구현 진행을 차단하는 수준이 아니다. 설계 문서의 트리 불일치는 구현 전후로 동기화하면 충분하다.

플랜은 39개 Task로 체계적으로 분할되어 있고, Phase 간 의존성이 명확하며, 검증 전략이 각 Phase에 대응한다. 구현을 진행해도 좋다.
