# MVP Scaffolding -- Task Breakdown

## 개요

이 문서는 `2026-03-09-mvp-scaffolding-plan.md`의 39개 Task를 2-5분 단위로 상세 분해한 실행 계획이다.
구현 에이전트는 이 문서만 보고 순서대로 실행할 수 있어야 한다.

**참조 문서:**
- 전략 플랜: `docs/plans/2026-03-09-mvp-scaffolding-plan.md`
- 설계 문서: `docs/plans/2026-03-09-mvp-scaffolding-design.md`
- 컨텍스트: `docs/plans/2026-03-09-mvp-scaffolding-context.md`

**검증 기준:**
- Rust: `cargo check`, `cargo test` (모델/Repository 레이어)
- Frontend: `npm run build` (TypeScript 컴파일)
- 통합: `cargo tauri dev` (빌드 + 실행)

---

## Batch 1: 프로젝트 초기화 (Tasks 1-3)

> **목표**: Tauri 2 프로젝트를 생성하고 Rust/Node 의존성을 추가한다.

### Task 1: Tauri 2 + React + TypeScript 프로젝트 생성

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟡 (create-tauri-app 템플릿 변경 가능성)
- **Files**: `package.json`, `tsconfig.json`, `vite.config.ts`, `src/main.tsx`, `src/App.tsx`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs` (약 10개, 자동 생성)
- **Changes**:
  - 프로젝트 루트(`/Users/carpdm/Workspace/RunFrame`)에서 `create-tauri-app` 실행
  - 옵션: React + TypeScript + Vite 선택
  - **주의**: 이미 git init된 디렉토리이므로, `create-tauri-app`이 현재 디렉토리에 생성하도록 하거나 임시 디렉토리에서 생성 후 파일 이동
  - `tauri.conf.json`에서 `identifier`를 `com.runframe.app`으로 설정
  - `tauri.conf.json`에서 `version`을 `0.1.0`으로 설정
- **TDD Steps**:
  1. 생성 전: 프로젝트 디렉토리가 비어있음 확인 (`ls src-tauri` 실패)
  2. `npm create tauri-app@latest . -- --template react-ts` 또는 동등 커맨드 실행
  3. `npm install` 후 `cargo check --manifest-path src-tauri/Cargo.toml` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공 + `npm run build` 성공
- **Dependencies**: none

### Task 2: Cargo.toml에 Rust 의존성 추가

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/Cargo.toml`
- **Changes**:
  - `[dependencies]` 섹션에 추가:
    - `rusqlite = { version = "0.31", features = ["bundled"] }`
    - `serde = { version = "1", features = ["derive"] }`
    - `serde_json = "1"`
    - `uuid = { version = "1", features = ["v4"] }`
    - `chrono = { version = "0.4", features = ["serde"] }`
    - `thiserror = "1"`
  - 기존 tauri, tauri-build 의존성은 유지
- **TDD Steps**:
  1. `cargo check --manifest-path src-tauri/Cargo.toml` 실행 (현재 성공 상태 확인)
  2. Cargo.toml에 의존성 추가
  3. `cargo check --manifest-path src-tauri/Cargo.toml` 재실행하여 의존성 해소 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공 (첫 빌드 시 rusqlite bundled 컴파일로 시간 소요)
- **Dependencies**: Task 1

### Task 3: package.json에 프론트엔드 의존성 추가

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `package.json`
- **Changes**:
  - `dependencies`에 추가:
    - `@tanstack/react-query` (v5)
    - `zustand`
  - `devDependencies`에 추가 (Task 4에서 Tailwind 설정 시 필요):
    - `tailwindcss`, `postcss`, `autoprefixer`
    - `class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react`
- **TDD Steps**:
  1. `npm run build` 성공 확인 (현재 상태)
  2. `npm install @tanstack/react-query zustand` 실행
  3. `npm install -D tailwindcss postcss autoprefixer class-variance-authority clsx tailwind-merge lucide-react` 실행
  4. `npm run build` 재실행하여 빌드 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 1

---

## Batch 2: 프론트엔드 설정 + .gitignore (Tasks 4-6)

> **목표**: Tailwind CSS, shadcn/ui 설정 완료 및 .gitignore 정리. Phase 1 최종 빌드 검증.

### Task 4: Tailwind CSS 설정

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `tailwind.config.ts`, `postcss.config.js`, `src/index.css` (또는 `globals.css`)
- **Changes**:
  - `tailwind.config.ts` 생성: content 경로에 `./src/**/*.{ts,tsx}` 포함
  - `postcss.config.js` 생성: tailwindcss, autoprefixer 플러그인 등록
  - 기존 CSS 파일(create-tauri-app이 생성한 것)에 Tailwind 디렉티브 추가:
    ```css
    @tailwind base;
    @tailwind components;
    @tailwind utilities;
    ```
  - create-tauri-app이 생성한 기본 CSS 스타일은 삭제하고 Tailwind로 대체
- **TDD Steps**:
  1. `npm run build` 성공 확인 (현재 상태)
  2. `npx tailwindcss init -p --ts` 또는 수동으로 config 파일 생성
  3. CSS 파일에 Tailwind 디렉티브 추가
  4. `npm run build` 성공 확인 + App.tsx에서 Tailwind 클래스(`className="text-red-500"`) 적용 후 빌드 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 3

### Task 5: shadcn/ui 초기화 + 경로 alias 설정

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟡 (Tauri 프로젝트 구조와 충돌 가능)
- **Files**: `components.json`, `tsconfig.json`, `vite.config.ts`, `src/lib/utils.ts`, `tsconfig.app.json` (있는 경우)
- **Changes**:
  - `tsconfig.json`(및 `tsconfig.app.json`)에 path alias 추가:
    ```json
    "paths": {
      "@/*": ["./src/*"]
    }
    ```
  - `vite.config.ts`에 resolve.alias 추가:
    ```ts
    resolve: {
      alias: {
        "@": path.resolve(__dirname, "./src"),
      },
    }
    ```
  - `npx shadcn@latest init` 실행 (또는 수동 설정)
  - `src/lib/utils.ts` 생성: `cn()` 유틸리티 함수 (clsx + tailwind-merge)
- **TDD Steps**:
  1. `npm run build` 성공 확인 (현재 상태)
  2. path alias 설정 → `npm run build` 확인
  3. shadcn init 실행 또는 수동 설정
  4. `src/lib/utils.ts`에서 `cn` 함수 import 가능 확인 (`npm run build`)
- **Verify**: `npm run build` 성공 + `@/` alias가 동작하는지 확인
- **Dependencies**: Task 4

### Task 6: .gitignore 업데이트 + Phase 1 최종 빌드

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `.gitignore`
- **Changes**:
  - `.gitignore`에 SQLite 관련 패턴 추가:
    ```
    *.db
    *.db-journal
    *.db-wal
    ```
  - create-tauri-app이 생성한 `.gitignore`에 이미 포함된 패턴(node_modules, target 등)은 유지
- **TDD Steps**:
  1. `.gitignore` 파일 읽기
  2. SQLite 패턴 추가
  3. `cargo tauri dev` 빌드 시작 → 앱 윈도우 표시 확인 (빈 React 앱)
- **Verify**: `.gitignore`에 `*.db`, `*.db-journal`, `*.db-wal` 포함 확인. `cargo tauri dev` 빌드 성공 (Phase 1 전체 검증)
- **Dependencies**: Task 2, Task 5

---

## Batch 3: Rust 도메인 모델 (Tasks 7-9)

> **목표**: 핵심 도메인 모델 struct 정의 (Task, Step, Policy).

### Task 7: models/mod.rs + models/task.rs

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/models/mod.rs`, `src-tauri/src/models/task.rs`
- **Changes**:
  - `src-tauri/src/models/` 디렉토리 생성
  - `models/mod.rs`: 하위 모듈 선언 (`pub mod task;` 등 -- 이후 Task에서 추가)
  - `models/task.rs`:
    ```rust
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum TaskStatus {
        Draft, Queued, Running, Blocked, Done, Failed, Cancelled,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Task {
        pub task_id: String,
        pub project_id: String,
        pub title: String,
        pub objective: Option<String>,
        pub selected_policy: String,
        pub provider_binding: Option<String>,
        pub status: TaskStatus,
        pub created_at: String,
        pub updated_at: String,
    }
    ```
  - `lib.rs`에 `mod models;` 추가
  - Task impl에 `cancel()` 메서드 추가 — 하위 Step의 pending/running/blocked를 cancelled로 전환하는 Aggregate Root 불변량 로직
  - `pub trait TaskRepository: Send + Sync` 정의 (insert, list, get, update_status 시그니처)
- **TDD Steps**:
  1. `cargo check` 성공 확인 (현재 상태)
  2. models 디렉토리와 파일 생성
  3. `cargo check` 성공 확인 (모델 컴파일)
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 6

### Task 8: models/step.rs

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/models/step.rs`
- **Changes**:
  - `models/step.rs` 생성:
    ```rust
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum StepType {
        Inspect, Plan, Approval, Implement, Test, Review, Notes,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum StepStatus {
        Pending, Running, Blocked, Done, Failed, Cancelled,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Step {
        pub step_id: String,
        pub task_id: String,
        pub step_type: StepType,
        pub provider: Option<String>,
        pub status: StepStatus,
        pub order_index: i32,
        pub started_at: Option<String>,
        pub ended_at: Option<String>,
        pub inputs: Option<String>,   // JSON
        pub outputs: Option<String>,  // JSON
        pub logs: Option<String>,
        pub risk_flags: Option<String>, // JSON
    }
    ```
  - `models/mod.rs`에 `pub mod step;` 추가
  - `pub trait StepRepository: Send + Sync` 정의
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. step.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 7

### Task 9: models/policy.rs

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/models/policy.rs`
- **Changes**:
  - `models/policy.rs` 생성:
    ```rust
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Policy {
        pub policy_id: String,
        pub name: String,
        pub description: Option<String>,
        pub steps_template: String,    // JSON
        pub default_provider: Option<String>,
        pub risk_rules: Option<String>, // JSON
    }
    ```
  - `models/mod.rs`에 `pub mod policy;` 추가
  - `pub trait PolicyRepository: Send + Sync` 정의
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. policy.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 7

---

## Batch 4: Rust 도메인 모델 계속 + Provider (Tasks 10-12)

> **목표**: 나머지 도메인 모델과 Provider trait 정의.

### Task 10: models/provider.rs

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/models/provider.rs`
- **Changes**:
  - `models/provider.rs` 생성:
    ```rust
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum ProviderStatus {
        Available, Unavailable, Error,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Provider {
        pub provider_id: String,
        pub name: String,
        pub cli_command: String,
        pub supports_plan: bool,
        pub supports_patch: bool,
        pub supports_review: bool,
        pub supports_long_run: bool,
        pub status: ProviderStatus,
    }
    ```
  - `models/mod.rs`에 `pub mod provider;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. provider.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 7

### Task 11: models/approval.rs

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/models/approval.rs`
- **Changes**:
  - `models/approval.rs` 생성:
    ```rust
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum ApprovalTrigger {
        PlanComplete, RiskFile, TestFailure, Deletion,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum ApprovalAction {
        Approve, Reject, Retry,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ApprovalRecord {
        pub approval_id: String,
        pub step_id: String,
        pub trigger: ApprovalTrigger,
        pub action: ApprovalAction,
        pub comment: Option<String>,
        pub created_at: String,
    }
    ```
  - `models/mod.rs`에 `pub mod approval;` 추가
  - `pub trait ApprovalRepository: Send + Sync` 정의
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. approval.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 7

### Task 12: providers/traits.rs + providers/mod.rs

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/providers/mod.rs`, `src-tauri/src/providers/traits.rs`
- **Changes**:
  - `src-tauri/src/providers/` 디렉토리 생성
  - `providers/traits.rs`:
    ```rust
    use crate::models::step::Step;

    pub trait ProviderTrait {
        fn name(&self) -> &str;
        fn execute_step(&self, step: &Step) -> Result<String, String>;
        fn is_available(&self) -> bool;
    }
    ```
  - `providers/mod.rs`: `pub mod traits;` + 이후 구현체 모듈 선언용
  - `lib.rs`에 `mod providers;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. providers 디렉토리와 파일 생성
  3. `cargo check` 성공 확인 (trait이 Step 모델을 참조하므로 Task 8 의존)
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 10 (models 전체가 완성되어야 trait에서 참조 가능)

---

## Batch 5: Provider 구현체 + DB 기반 (Tasks 13-15)

> **목표**: Provider stub 구현, Database 구조체 생성, 에러 타입 정의.

### Task 13: providers/claude_code.rs + codex_cli.rs (stub)

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/providers/claude_code.rs`, `src-tauri/src/providers/codex_cli.rs`
- **Changes**:
  - `claude_code.rs`: `ClaudeCodeProvider` struct + `ProviderTrait` impl (모든 메서드 stub)
    - `execute_step` → `Ok("stub: claude-code executed".into())`
    - `is_available` → `true`
  - `codex_cli.rs`: `CodexCliProvider` struct + `ProviderTrait` impl (동일 패턴)
  - `providers/mod.rs`에 `pub mod claude_code; pub mod codex_cli;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. 두 파일 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 12

### Task 14: database/mod.rs + lib.rs State 등록

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟡 (Tauri 2 State 등록 패턴)
- **Files**: `src-tauri/src/database/mod.rs`, `src-tauri/src/lib.rs`
- **Changes**:
  - `src-tauri/src/database/` 디렉토리 생성
  - `database/mod.rs`:
    ```rust
    use rusqlite::Connection;
    use std::sync::Mutex;
    use std::path::PathBuf;

    pub struct Database {
        pub conn: Mutex<Connection>,
    }

    impl Database {
        pub fn new(db_path: PathBuf) -> Result<Self, rusqlite::Error> {
            std::fs::create_dir_all(db_path.parent().unwrap()).ok();
            let conn = Connection::open(&db_path)?;
            conn.execute_batch("PRAGMA journal_mode=WAL;")?;
            Ok(Self { conn: Mutex::new(conn) })
        }
    }
    ```
  - `lib.rs`에 `mod database;` 추가
  - `lib.rs`의 `Builder` 설정에 `.setup()` 추가:
    ```rust
    .setup(|app| {
        use tauri::Manager;
        let db_path = app.path().app_data_dir()
            .expect("failed to get app data dir") // TODO: 프로덕션에서는 에러 다이얼로그
            .join("runframe.db");
        let database = database::Database::new(db_path)
            .expect("failed to initialize database");
        app.manage(database);
        Ok(())
    })
    ```
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. database/mod.rs 생성 + lib.rs 수정
  3. `cargo check` 성공 확인 (rusqlite, Mutex 사용 컴파일)
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 6

### Task 15: error.rs (AppError)

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/error.rs`
- **Changes**:
  - `error.rs` 생성:
    ```rust
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum AppError {
        #[error("Database error: {0}")]
        Database(#[from] rusqlite::Error),
        #[error("Not found: {0}")]
        NotFound(String),
        #[error("Invalid operation: {0}")]
        InvalidOperation(String),
        #[error("Serialization error: {0}")]
        Serialization(#[from] serde_json::Error),
    }

    impl From<AppError> for String {
        fn from(err: AppError) -> String {
            err.to_string()
        }
    }
    ```
  - `lib.rs`에 `mod error;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. error.rs 생성 + lib.rs 수정
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 6

---

## Batch 6: DB 스키마 + 마이그레이션 (Tasks 16-18)

> **목표**: SQLite 테이블 정의, 마이그레이션 시스템, 첫 Repository 생성.

### Task 16: database/schema.rs

- **Estimate**: 4 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/database/schema.rs`
- **Changes**:
  - `schema.rs` 생성: 6개 테이블의 CREATE TABLE SQL 상수 정의
    - `tasks` (task_id, project_id, title, objective, selected_policy, provider_binding, status, created_at, updated_at)
    - `steps` (step_id, task_id FK, type, provider, status, order_index, started_at, ended_at, inputs, outputs, logs, risk_flags)
    - `policies` (policy_id, name, description, steps_template, default_provider, risk_rules)
    - `providers` (provider_id, name, cli_command, supports_plan, supports_patch, supports_review, supports_long_run, status)
    - `projects` (project_id, name, path, last_opened_at)
    - `approval_records` (approval_id, step_id FK, trigger, action, comment, created_at)
  - 모든 컬럼은 설계 문서의 Domain Models 섹션과 일치해야 함
  - `database/mod.rs`에 `pub mod schema;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. schema.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인 (SQL 문자열이므로 컴파일만으로 충분)
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 7, 8, 9, 10, 11 (모델 정의와 스키마가 일치해야 하므로)

### Task 17: database/migration.rs

- **Estimate**: 4 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src-tauri/src/database/migration.rs`
- **Changes**:
  - `migration.rs` 생성:
    - `_migrations` 메타 테이블 생성 SQL
    - `Migration` struct (version, description, sql)
    - `run_migrations(conn: &Connection)` 함수:
      1. `_migrations` 테이블 존재하지 않으면 생성
      2. 현재 적용된 최대 버전 조회
      3. 미적용 마이그레이션 순차 실행
      4. 각 마이그레이션 적용 후 `_migrations`에 기록
    - V1 마이그레이션: `schema.rs`의 6개 테이블 생성
  - `database/mod.rs`에 `pub mod migration;` 추가
  - `database/mod.rs`의 `Database::new()`에서 `migration::run_migrations()` 호출 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. migration.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
  4. (선택) `cargo test` -- `Database::new()`로 임시 DB 생성 후 마이그레이션 적용 확인하는 테스트 작성 가능
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공. 가능하면 `cargo test`로 마이그레이션 동작 확인
- **Dependencies**: Task 14, Task 16

### Task 18: database/repository/task_repository.rs + repository/mod.rs

- **Estimate**: 4 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src-tauri/src/database/repository/mod.rs`, `src-tauri/src/database/repository/task_repository.rs`
- **Changes**:
  - `src-tauri/src/database/repository/` 디렉토리 생성
  - `repository/mod.rs`: 하위 모듈 선언
  - `repository/task_repository.rs`:
    - `struct SqliteTaskRepository` 정의
    - `impl TaskRepository for SqliteTaskRepository` 구현
    - `insert(conn: &Connection, task: &Task) -> Result<(), AppError>` -- INSERT 실행
    - `list(conn: &Connection, project_id: &str) -> Result<Vec<Task>, AppError>` -- SELECT * WHERE project_id
    - `get(conn: &Connection, task_id: &str) -> Result<Task, AppError>` -- SELECT WHERE task_id
    - `update_status(conn: &Connection, task_id: &str, status: TaskStatus) -> Result<(), AppError>` -- UPDATE status
    - 각 함수는 실제 SQL 실행 (rusqlite `query_row`, `execute` 사용)
  - `database/mod.rs`에 `pub mod repository;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. repository 디렉토리와 파일 생성
  3. `cargo check` 성공 확인
  4. (선택) `cargo test` -- 인메모리 DB로 insert → get → list 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 14, Task 16

---

## Batch 7: 나머지 Repository (Tasks 19-21)

> **목표**: Step, Approval, Policy, Project Repository stub 완성.

### Task 19: database/repository/step_repository.rs

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/database/repository/step_repository.rs`
- **Changes**:
  - `step_repository.rs` 생성:
    - `struct SqliteStepRepository` 정의
    - `impl StepRepository for SqliteStepRepository` 구현
    - `insert(conn, step: &Step) -> Result<(), AppError>`
    - `list_by_task(conn, task_id: &str) -> Result<Vec<Step>, AppError>`
    - `get(conn, step_id: &str) -> Result<Step, AppError>`
    - `update_status(conn, step_id: &str, status: StepStatus) -> Result<(), AppError>`
  - `repository/mod.rs`에 `pub mod step_repository;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. step_repository.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 18

### Task 20: database/repository/approval_repository.rs

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/database/repository/approval_repository.rs`
- **Changes**:
  - `approval_repository.rs` 생성:
    - `struct SqliteApprovalRepository` 정의
    - `impl ApprovalRepository for SqliteApprovalRepository` 구현
    - `insert(conn, record: &ApprovalRecord) -> Result<(), AppError>`
    - `list_by_step(conn, step_id: &str) -> Result<Vec<ApprovalRecord>, AppError>`
  - `repository/mod.rs`에 `pub mod approval_repository;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. approval_repository.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 18

### Task 21: database/repository/policy_repository.rs + project_repository.rs

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/database/repository/policy_repository.rs`, `src-tauri/src/database/repository/project_repository.rs`
- **Changes**:
  - `policy_repository.rs`:
    - `struct SqlitePolicyRepository` 정의
    - `impl PolicyRepository for SqlitePolicyRepository` 구현
    - `list(conn) -> Result<Vec<Policy>, AppError>`
    - `get(conn, policy_id: &str) -> Result<Policy, AppError>`
    - `insert(conn, policy: &Policy) -> Result<(), AppError>`
  - `project_repository.rs`:
    - `struct SqliteProjectRepository` 정의
    - `impl ProjectRepository for SqliteProjectRepository` 구현
    - `upsert(conn, project: &Project) -> Result<(), AppError>` -- INSERT OR REPLACE
    - `list_recent(conn) -> Result<Vec<Project>, AppError>` -- ORDER BY last_opened_at DESC
    - `get(conn, project_id: &str) -> Result<Project, AppError>`
  - **참고**: Project 모델에 대한 struct가 아직 없음. `models/mod.rs`에 간단한 Project struct 추가 필요:
    ```rust
    // models/mod.rs 또는 별도 models/project.rs
    pub struct Project {
        pub project_id: String,
        pub name: String,
        pub path: String,
        pub last_opened_at: String,
    }
    ```
  - `repository/mod.rs`에 `pub mod policy_repository; pub mod project_repository;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. Project 모델이 없으면 `models/project.rs` 생성 + `models/mod.rs` 업데이트
  3. policy_repository.rs, project_repository.rs 생성 + repository/mod.rs 업데이트
  4. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 18

---

## Batch 8: IPC 커맨드 (Tasks 22-24)

> **목표**: Tauri IPC 커맨드 시그니처와 stub 구현.

### Task 22: commands/task.rs

- **Estimate**: 4 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src-tauri/src/commands/task.rs`
- **Changes**:
  - `src-tauri/src/commands/` 디렉토리 생성
  - `commands/task.rs`: 5개 IPC 커맨드 함수
    ```rust
    use tauri::State;
    use crate::database::Database;
    use crate::models::task::Task;

    #[tauri::command]
    pub fn create_task(
        db: State<Database>,
        project_id: String,
        title: String,
        objective: Option<String>,
        policy_id: String,
    ) -> Result<Task, String> {
        // stub: UUID 생성, Task 구조체 만들어 DB insert 후 반환
    }

    #[tauri::command]
    pub fn list_tasks(db: State<Database>, project_id: String) -> Result<Vec<Task>, String> { ... }

    #[tauri::command]
    pub fn get_task(db: State<Database>, task_id: String) -> Result<Task, String> { ... }

    #[tauri::command]
    pub fn run_task(db: State<Database>, task_id: String) -> Result<Task, String> { ... }

    #[tauri::command]
    pub fn cancel_task(db: State<Database>, task_id: String) -> Result<Task, String> { ... }
    ```
  - stub 구현: 실제 DB 호출 (Repository 사용) 또는 하드코딩된 stub 데이터 반환
  - `lib.rs`에 `mod commands;` 추가 (아직 invoke_handler에는 등록하지 않음 -- Task 26에서)
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. commands 디렉토리와 task.rs 생성 + lib.rs에 mod commands 추가
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 14, Task 15, Task 18

### Task 23: commands/step.rs

- **Estimate**: 4 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src-tauri/src/commands/step.rs`
- **Changes**:
  - `commands/step.rs`: 5개 IPC 커맨드 함수
    - `list_steps(db, task_id) -> Result<Vec<Step>, String>`
    - `get_step(db, step_id) -> Result<Step, String>`
    - `approve_step(db, step_id, comment) -> Result<ApprovalRecord, String>` -- ApprovalRecord 반환 (설계 문서 참조)
    - `reject_step(db, step_id, comment) -> Result<ApprovalRecord, String>` -- ApprovalRecord 반환
    - `retry_step(db, step_id) -> Result<Step, String>`
  - `commands/mod.rs` 생성 (아직 없으면): `pub mod task; pub mod step;`
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. step.rs 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 19, Task 20

### Task 24: commands/policy.rs + provider.rs + project.rs + commands/mod.rs

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src-tauri/src/commands/policy.rs`, `src-tauri/src/commands/provider.rs`, `src-tauri/src/commands/project.rs`, `src-tauri/src/commands/mod.rs`
- **Changes**:
  - `commands/policy.rs`:
    - `list_policies(db) -> Result<Vec<Policy>, String>`
    - `get_policy(db, policy_id) -> Result<Policy, String>`
  - `commands/provider.rs`:
    - `list_providers(db) -> Result<Vec<Provider>, String>`
    - `get_provider_status(db, provider_id) -> Result<Provider, String>`
  - `commands/project.rs`:
    - `open_project(db, path) -> Result<Project, String>`
    - `list_recent_projects(db) -> Result<Vec<Project>, String>`
  - `commands/mod.rs` 최종 업데이트: 모든 하위 모듈 선언
    ```rust
    pub mod task;
    pub mod step;
    pub mod policy;
    pub mod provider;
    pub mod project;
    ```
  - **구현 순서 권고**: policy.rs → provider.rs → project.rs → mod.rs 순으로 작성하여 컴파일 에러 범위 축소
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. 3개 파일 순차 생성 + mod.rs 업데이트
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 21

---

## Batch 9: 서비스 + 커맨드 등록 + Capabilities (Tasks 25-27)

> **목표**: 서비스 레이어 stub, lib.rs에 커맨드 등록, Tauri 2 capabilities 설정.

### Task 25: services/mod.rs + task_runner.rs + approval.rs (stub)

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src-tauri/src/services/mod.rs`, `src-tauri/src/services/task_runner.rs`, `src-tauri/src/services/approval.rs`
- **Changes**:
  - `src-tauri/src/services/` 디렉토리 생성
  - `services/mod.rs`: `pub mod task_runner; pub mod approval;`
  - `services/task_runner.rs`:
    ```rust
    use crate::database::Database;

    pub struct TaskRunner;

    impl TaskRunner {
        /// Task의 Step들을 순차 실행하는 오케스트레이터 (stub)
        pub fn run(_db: &Database, _task_id: &str) -> Result<(), String> {
            // TODO: 실제 Provider 호출, Step 상태 전이 구현
            Ok(())
        }
    }
    ```
  - `services/approval.rs`:
    ```rust
    pub struct ApprovalService;

    impl ApprovalService {
        /// Step의 승인 판정 로직 (stub)
        pub fn evaluate(_step_id: &str) -> Result<bool, String> {
            // TODO: risk_rules 기반 자동/수동 승인 판정
            Ok(true)
        }
    }
    ```
  - `lib.rs`에 `mod services;` 추가
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. services 디렉토리와 3개 파일 생성 + lib.rs 수정
  3. `cargo check` 성공 확인
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 22, Task 23

### Task 26: lib.rs에 모든 커맨드 등록 (.invoke_handler)

- **Estimate**: 3 minutes
- **Complexity**: 🟡
- **Risk**: 🟡 (커맨드 이름 불일치 시 런타임 에러)
- **Files**: `src-tauri/src/lib.rs`
- **Changes**:
  - `lib.rs`의 `Builder` 체이닝에 `.invoke_handler` 추가:
    ```rust
    .invoke_handler(tauri::generate_handler![
        commands::task::create_task,
        commands::task::list_tasks,
        commands::task::get_task,
        commands::task::run_task,
        commands::task::cancel_task,
        commands::step::list_steps,
        commands::step::get_step,
        commands::step::approve_step,
        commands::step::reject_step,
        commands::step::retry_step,
        commands::policy::list_policies,
        commands::policy::get_policy,
        commands::provider::list_providers,
        commands::provider::get_provider_status,
        commands::project::open_project,
        commands::project::list_recent_projects,
    ])
    ```
  - 총 16개 커맨드 등록
- **TDD Steps**:
  1. `cargo check` 성공 확인
  2. lib.rs에 invoke_handler 추가
  3. `cargo check` 성공 확인 (커맨드 시그니처 불일치 시 컴파일 에러로 감지)
- **Verify**: `cargo check --manifest-path src-tauri/Cargo.toml` 성공
- **Dependencies**: Task 22, 23, 24, 25

### Task 27: capabilities/default.json에 IPC 커맨드 권한 등록

- **Estimate**: 3 minutes
- **Complexity**: 🟡
- **Risk**: 🟡 (Tauri 2 capabilities 형식 정확성)
- **Files**: `src-tauri/capabilities/default.json`
- **Changes**:
  - `src-tauri/capabilities/default.json` 수정 (create-tauri-app이 기본 파일을 생성해 둠)
  - 16개 커스텀 IPC 커맨드에 대한 권한 추가
  - Tauri 2 capabilities 형식 참조:
    ```json
    {
      "identifier": "default",
      "description": "Capability for the main window",
      "windows": ["main"],
      "permissions": [
        "core:default",
        "create_task",
        "list_tasks",
        "get_task",
        "run_task",
        "cancel_task",
        "list_steps",
        "get_step",
        "approve_step",
        "reject_step",
        "retry_step",
        "list_policies",
        "get_policy",
        "list_providers",
        "get_provider_status",
        "open_project",
        "list_recent_projects"
      ]
    }
    ```
  - **주의**: Tauri 2의 정확한 커스텀 커맨드 권한 형식은 버전에 따라 다를 수 있음. `cargo tauri dev` 실행 시 권한 에러가 발생하면 형식 조정 필요
- **TDD Steps**:
  1. capabilities/default.json 현재 내용 확인
  2. 커스텀 커맨드 권한 추가
  3. `cargo tauri dev` 빌드 성공 확인 (Phase 4 전체 검증)
- **Verify**: `cargo tauri dev` 빌드 성공. 앱 실행 시 권한 관련 에러 없음
- **Dependencies**: Task 26

---

## Batch 10: 프론트엔드 타입 + API 래퍼 (Tasks 28-30)

> **목표**: TypeScript 타입 정의, Tauri invoke 래퍼, TanStack Query 설정.

### Task 28: src/types/ -- 6개 타입 파일

- **Estimate**: 5 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src/types/task.ts`, `src/types/step.ts`, `src/types/policy.ts`, `src/types/provider.ts`, `src/types/approval.ts`, `src/types/project.ts`
- **Changes**:
  - 각 파일은 Rust 모델과 **정확히** 일치하는 TypeScript 타입/enum 정의
  - `task.ts`:
    ```typescript
    export type TaskStatus = 'draft' | 'queued' | 'running' | 'blocked' | 'done' | 'failed' | 'cancelled';
    export interface Task {
      task_id: string;
      project_id: string;
      title: string;
      objective: string | null;
      selected_policy: string;
      provider_binding: string | null;
      status: TaskStatus;
      created_at: string;
      updated_at: string;
    }
    ```
  - 나머지 5개 파일도 동일 패턴 (설계 문서 Domain Models 섹션 참조)
  - `src/types/` 디렉토리 생성 필요
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. types 디렉토리와 6개 파일 생성
  3. `npm run build` 성공 확인 (타입 파일만이므로 import 없이도 컴파일)
- **Verify**: `npm run build` 성공
- **Dependencies**: Phase 2 전체 (Rust 모델 완성 후 TypeScript 타입 동기화)

### Task 29: src/lib/api/ -- 5개 API 래퍼

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src/lib/api/tasks.ts`, `src/lib/api/steps.ts`, `src/lib/api/policies.ts`, `src/lib/api/providers.ts`, `src/lib/api/projects.ts`
- **Changes**:
  - 각 파일은 `@tauri-apps/api/core`의 `invoke` 함수를 래핑하여 타입 안전성 제공
  - `tasks.ts` 예시:
    ```typescript
    import { invoke } from '@tauri-apps/api/core';
    import type { Task } from '@/types/task';

    export async function createTask(projectId: string, title: string, objective: string | null, policyId: string): Promise<Task> {
      return invoke<Task>('create_task', { projectId, title, objective, policyId });
    }

    export async function listTasks(projectId: string): Promise<Task[]> {
      return invoke<Task[]>('list_tasks', { projectId });
    }
    // ... get_task, run_task, cancel_task
    ```
  - **주의**: Tauri 2의 invoke 파라미터 이름은 Rust 커맨드의 파라미터 이름과 **camelCase ↔ snake_case** 변환이 자동 적용됨
  - `src/lib/api/` 디렉토리 생성 필요
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. api 디렉토리와 5개 파일 생성
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 28

### Task 30: src/lib/query/ -- queryClient, queries, mutations

- **Estimate**: 4 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src/lib/query/queryClient.ts`, `src/lib/query/queries.ts`, `src/lib/query/mutations.ts`
- **Changes**:
  - `queryClient.ts`:
    ```typescript
    import { QueryClient } from '@tanstack/react-query';
    export const queryClient = new QueryClient({
      defaultOptions: {
        queries: { retry: 1, staleTime: 5000 },
      },
    });
    ```
  - `queries.ts`: queryKey + queryFn 정의 (API 래퍼 사용)
    ```typescript
    import { queryOptions } from '@tanstack/react-query';
    import * as tasksApi from '@/lib/api/tasks';

    export const taskQueries = {
      list: (projectId: string) => queryOptions({
        queryKey: ['tasks', projectId],
        queryFn: () => tasksApi.listTasks(projectId),
      }),
      detail: (taskId: string) => queryOptions({
        queryKey: ['tasks', taskId],
        queryFn: () => tasksApi.getTask(taskId),
      }),
    };
    // step, policy, provider, project 쿼리도 동일 패턴
    ```
  - `mutations.ts`: useMutation 팩토리 함수 정의
  - `src/lib/query/` 디렉토리 생성 필요
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. query 디렉토리와 3개 파일 생성
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 29

---

## Batch 11: 상태 관리 + Hooks (Tasks 31-32)

> **목표**: Zustand UI 스토어와 비즈니스 로직 훅 생성.

### Task 31: src/lib/store/uiStore.ts

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src/lib/store/uiStore.ts`
- **Changes**:
  - `src/lib/store/` 디렉토리 생성
  - `uiStore.ts`:
    ```typescript
    import { create } from 'zustand';

    interface UIState {
      selectedTaskId: string | null;
      selectedStepId: string | null;
      sidebarOpen: boolean;
      activePanel: 'main' | 'detail' | 'terminal';
      setSelectedTaskId: (id: string | null) => void;
      setSelectedStepId: (id: string | null) => void;
      toggleSidebar: () => void;
      setActivePanel: (panel: 'main' | 'detail' | 'terminal') => void;
    }

    export const useUIStore = create<UIState>((set) => ({
      selectedTaskId: null,
      selectedStepId: null,
      sidebarOpen: true,
      activePanel: 'main',
      setSelectedTaskId: (id) => set({ selectedTaskId: id }),
      setSelectedStepId: (id) => set({ selectedStepId: id }),
      toggleSidebar: () => set((s) => ({ sidebarOpen: !s.sidebarOpen })),
      setActivePanel: (panel) => set({ activePanel: panel }),
    }));
    ```
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. store 디렉토리와 uiStore.ts 생성
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 3

### Task 32: src/hooks/ -- useTask, useStep, useProject

- **Estimate**: 4 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src/hooks/useTask.ts`, `src/hooks/useStep.ts`, `src/hooks/useProject.ts`
- **Changes**:
  - `src/hooks/` 디렉토리 생성
  - `useTask.ts`:
    ```typescript
    import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
    import { taskQueries } from '@/lib/query/queries';
    import * as tasksApi from '@/lib/api/tasks';

    export function useTaskList(projectId: string) {
      return useQuery(taskQueries.list(projectId));
    }

    export function useTask(taskId: string) {
      return useQuery(taskQueries.detail(taskId));
    }

    export function useCreateTask() {
      const qc = useQueryClient();
      return useMutation({
        mutationFn: (params: { projectId: string; title: string; objective: string | null; policyId: string }) =>
          tasksApi.createTask(params.projectId, params.title, params.objective, params.policyId),
        onSuccess: () => { qc.invalidateQueries({ queryKey: ['tasks'] }); },
      });
    }
    ```
  - `useStep.ts`, `useProject.ts`도 동일 패턴
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. hooks 디렉토리와 3개 파일 생성
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 30, Task 31

---

## Batch 12: UI 레이아웃 (Tasks 33-34)

> **목표**: 5개 패널 레이아웃 구조 구현.

### Task 33: App.tsx Grid 레이아웃 + TopBar + Sidebar

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src/App.tsx`, `src/components/layout/TopBar.tsx`, `src/components/layout/Sidebar.tsx`
- **Changes**:
  - `src/components/layout/` 디렉토리 생성
  - `TopBar.tsx`: 앱 타이틀("Runframe"), 프로젝트 선택 (placeholder), 설정 버튼 (placeholder)
    ```tsx
    export function TopBar() {
      return (
        <div className="h-12 border-b flex items-center px-4 bg-background">
          <h1 className="text-lg font-semibold">Runframe</h1>
        </div>
      );
    }
    ```
  - `Sidebar.tsx`: Task 목록 영역 (placeholder 텍스트)
    ```tsx
    export function Sidebar() {
      return (
        <div className="w-64 border-r h-full p-4 bg-background">
          <h2 className="text-sm font-medium mb-2">Tasks</h2>
          <p className="text-xs text-muted-foreground">No tasks yet</p>
        </div>
      );
    }
    ```
  - `App.tsx`: CSS Grid로 5개 패널 레이아웃 구성
    ```tsx
    <div className="h-screen flex flex-col">
      <TopBar />
      <div className="flex flex-1 overflow-hidden">
        <Sidebar />
        <MainPanel />
        <DetailPanel />
      </div>
      <TerminalPanel />
    </div>
    ```
    (MainPanel, DetailPanel, TerminalPanel은 Task 34에서 구현. 여기서는 placeholder div)
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. layout 디렉토리와 컴포넌트 생성 + App.tsx 수정
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 32

### Task 34: MainPanel + DetailPanel + TerminalPanel

- **Estimate**: 4 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src/components/layout/MainPanel.tsx`, `src/components/layout/DetailPanel.tsx`, `src/components/layout/TerminalPanel.tsx`
- **Changes**:
  - `MainPanel.tsx`: Task Timeline 영역 (placeholder)
    ```tsx
    export function MainPanel() {
      return (
        <div className="flex-1 p-4 overflow-auto">
          <h2 className="text-sm font-medium mb-2">Timeline</h2>
          <p className="text-xs text-muted-foreground">Select a task to view timeline</p>
        </div>
      );
    }
    ```
  - `DetailPanel.tsx`: Step 상세 영역 (placeholder)
    ```tsx
    export function DetailPanel() {
      return (
        <div className="w-80 border-l p-4 overflow-auto">
          <h2 className="text-sm font-medium mb-2">Details</h2>
          <p className="text-xs text-muted-foreground">Select a step to view details</p>
        </div>
      );
    }
    ```
  - `TerminalPanel.tsx`: 터미널 출력 영역 (placeholder)
    ```tsx
    export function TerminalPanel() {
      return (
        <div className="h-48 border-t p-4 bg-black text-green-400 font-mono text-sm">
          <p>Terminal output will appear here</p>
        </div>
      );
    }
    ```
  - App.tsx에서 placeholder div를 실제 컴포넌트로 교체
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. 3개 컴포넌트 생성 + App.tsx에서 import/사용
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 33

---

## Batch 13: Task/Step 컴포넌트 + 공통 (Tasks 35-37)

> **목표**: Task, Step UI 컴포넌트와 공통 StatusBadge 생성.

### Task 35: TaskTimeline + TaskCard + TaskCreateDialog

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src/components/task/TaskTimeline.tsx`, `src/components/task/TaskCard.tsx`, `src/components/task/TaskCreateDialog.tsx`
- **Changes**:
  - `src/components/task/` 디렉토리 생성
  - `TaskCard.tsx`: Task 정보를 카드 형태로 표시 (title, status badge, created_at)
    ```tsx
    import type { Task } from '@/types/task';
    import { StatusBadge } from '@/components/common/StatusBadge';

    interface TaskCardProps { task: Task; onClick?: () => void; }
    export function TaskCard({ task, onClick }: TaskCardProps) {
      return (
        <div className="p-3 border rounded cursor-pointer hover:bg-accent" onClick={onClick}>
          <div className="flex justify-between items-center">
            <span className="font-medium text-sm">{task.title}</span>
            <StatusBadge status={task.status} />
          </div>
        </div>
      );
    }
    ```
  - `TaskTimeline.tsx`: TaskCard 목록 렌더링 (useTaskList 훅 사용)
  - `TaskCreateDialog.tsx`: Task 생성 폼 (placeholder -- title, objective 입력, policy 선택)
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. task 디렉토리와 3개 컴포넌트 생성
  3. `npm run build` 성공 확인 (StatusBadge는 Task 37에서 생성하므로, 빌드 순서에 따라 placeholder import 필요)
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 33

### Task 36: StepList + StepDetail + ApprovalDialog

- **Estimate**: 5 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src/components/step/StepList.tsx`, `src/components/step/StepDetail.tsx`, `src/components/step/ApprovalDialog.tsx`
- **Changes**:
  - `src/components/step/` 디렉토리 생성
  - `StepList.tsx`: Step 목록 렌더링 (order_index 순서)
    ```tsx
    import type { Step } from '@/types/step';

    interface StepListProps { steps: Step[]; onSelect?: (stepId: string) => void; }
    export function StepList({ steps, onSelect }: StepListProps) {
      return (
        <div className="space-y-2">
          {steps.map((step) => (
            <div key={step.step_id} className="p-2 border rounded cursor-pointer hover:bg-accent text-sm"
              onClick={() => onSelect?.(step.step_id)}>
              <span>{step.order_index}. {step.step_type}</span>
            </div>
          ))}
        </div>
      );
    }
    ```
  - `StepDetail.tsx`: 선택된 Step의 상세 정보 표시 (status, inputs, outputs, logs)
  - `ApprovalDialog.tsx`: 승인/거부 다이얼로그 (placeholder -- approve/reject 버튼, comment 입력)
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. step 디렉토리와 3개 컴포넌트 생성
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 33

### Task 37: StatusBadge 공통 컴포넌트

- **Estimate**: 2 minutes
- **Complexity**: 🟢
- **Risk**: 🟢
- **Files**: `src/components/common/StatusBadge.tsx`
- **Changes**:
  - `src/components/common/` 디렉토리 생성
  - `StatusBadge.tsx`:
    ```tsx
    import { cn } from '@/lib/utils';

    const statusColors: Record<string, string> = {
      draft: 'bg-gray-200 text-gray-700',
      queued: 'bg-blue-100 text-blue-700',
      running: 'bg-yellow-100 text-yellow-700',
      blocked: 'bg-orange-100 text-orange-700',
      done: 'bg-green-100 text-green-700',
      failed: 'bg-red-100 text-red-700',
      cancelled: 'bg-gray-100 text-gray-500',
      pending: 'bg-gray-200 text-gray-700',
      available: 'bg-green-100 text-green-700',
      unavailable: 'bg-gray-100 text-gray-500',
      error: 'bg-red-100 text-red-700',
    };

    interface StatusBadgeProps { status: string; }
    export function StatusBadge({ status }: StatusBadgeProps) {
      return (
        <span className={cn('px-2 py-0.5 rounded-full text-xs font-medium', statusColors[status] ?? 'bg-gray-200')}>
          {status}
        </span>
      );
    }
    ```
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. common 디렉토리와 StatusBadge.tsx 생성
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 33

---

## Batch 14: 최종 조립 + 검증 (Tasks 38-39)

> **목표**: QueryClientProvider 설정, 레이아웃 조합 완성, 전체 빌드 검증.

### Task 38: main.tsx QueryClientProvider + App.tsx 레이아웃 조합

- **Estimate**: 4 minutes
- **Complexity**: 🟡
- **Risk**: 🟢
- **Files**: `src/main.tsx`, `src/App.tsx`
- **Changes**:
  - `main.tsx` 수정: QueryClientProvider로 App 래핑
    ```tsx
    import React from 'react';
    import ReactDOM from 'react-dom/client';
    import { QueryClientProvider } from '@tanstack/react-query';
    import { queryClient } from '@/lib/query/queryClient';
    import App from './App';
    import './index.css';

    ReactDOM.createRoot(document.getElementById('root')!).render(
      <React.StrictMode>
        <QueryClientProvider client={queryClient}>
          <App />
        </QueryClientProvider>
      </React.StrictMode>,
    );
    ```
  - `App.tsx` 최종 조합: 모든 layout 컴포넌트 import 및 사용 확인
    - TopBar, Sidebar, MainPanel, DetailPanel, TerminalPanel이 모두 렌더링되는지 확인
    - create-tauri-app 기본 코드(카운터 등) 제거
- **TDD Steps**:
  1. `npm run build` 성공 확인
  2. main.tsx, App.tsx 수정
  3. `npm run build` 성공 확인
- **Verify**: `npm run build` 성공
- **Dependencies**: Task 34, 35, 36, 37

### Task 39: 전체 빌드 + 통합 검증

- **Estimate**: 3 minutes
- **Complexity**: 🟢
- **Risk**: 🟡 (빌드 오류 가능)
- **Files**: 없음 (코드 변경 없음, 검증만)
- **Changes**: 없음
- **TDD Steps**:
  1. `cargo check --manifest-path src-tauri/Cargo.toml` 성공 확인
  2. `npm run build` 성공 확인
  3. `cargo tauri dev` 실행:
     - 앱 윈도우 표시 확인
     - 5개 패널 레이아웃 렌더링 확인 (TopBar, Sidebar, MainPanel, DetailPanel, TerminalPanel)
     - 콘솔에 에러 없음 확인
  4. 앱 데이터 디렉토리에 `runframe.db` 파일 생성 확인
- **Verify**:
  - `cargo check` 성공
  - `npm run build` 성공
  - `cargo tauri dev` 빌드 성공 + 앱 실행
  - 5개 패널 레이아웃 표시
  - SQLite DB 파일 생성됨
- **Dependencies**: Task 38

---

## 자체 검증: 설계 문서 파일 커버리지

모든 설계 문서에 명시된 파일이 Task에 포함되어 있는지 확인한다.

### Rust 백엔드 파일 매핑

| 파일 | Task |
|------|------|
| `main.rs` | Task 1 (자동 생성) |
| `lib.rs` | Task 1 (자동 생성), Task 7/14/15/25/26 (수정) |
| `error.rs` | Task 15 |
| `models/mod.rs` | Task 7 |
| `models/task.rs` | Task 7 |
| `models/step.rs` | Task 8 |
| `models/policy.rs` | Task 9 |
| `models/provider.rs` | Task 10 |
| `models/approval.rs` | Task 11 |
| `providers/mod.rs` | Task 12 |
| `providers/traits.rs` | Task 12 |
| `providers/claude_code.rs` | Task 13 |
| `providers/codex_cli.rs` | Task 13 |
| `database/mod.rs` | Task 14 |
| `database/schema.rs` | Task 16 |
| `database/migration.rs` | Task 17 |
| `database/repository/mod.rs` | Task 18 |
| `database/repository/task_repository.rs` | Task 18 |
| `database/repository/step_repository.rs` | Task 19 |
| `database/repository/approval_repository.rs` | Task 20 |
| `database/repository/policy_repository.rs` | Task 21 |
| `database/repository/project_repository.rs` | Task 21 |
| `commands/mod.rs` | Task 22/24 |
| `commands/task.rs` | Task 22 |
| `commands/step.rs` | Task 23 |
| `commands/policy.rs` | Task 24 |
| `commands/provider.rs` | Task 24 |
| `commands/project.rs` | Task 24 |
| `services/mod.rs` | Task 25 |
| `services/task_runner.rs` | Task 25 |
| `services/approval.rs` | Task 25 |

### React 프론트엔드 파일 매핑

| 파일 | Task |
|------|------|
| `main.tsx` | Task 1 (자동 생성), Task 38 (수정) |
| `App.tsx` | Task 1 (자동 생성), Task 33/38 (수정) |
| `types/task.ts` | Task 28 |
| `types/step.ts` | Task 28 |
| `types/policy.ts` | Task 28 |
| `types/provider.ts` | Task 28 |
| `types/approval.ts` | Task 28 |
| `types/project.ts` | Task 28 |
| `lib/api/tasks.ts` | Task 29 |
| `lib/api/steps.ts` | Task 29 |
| `lib/api/policies.ts` | Task 29 |
| `lib/api/providers.ts` | Task 29 |
| `lib/api/projects.ts` | Task 29 |
| `lib/query/queryClient.ts` | Task 30 |
| `lib/query/queries.ts` | Task 30 |
| `lib/query/mutations.ts` | Task 30 |
| `lib/store/uiStore.ts` | Task 31 |
| `hooks/useTask.ts` | Task 32 |
| `hooks/useStep.ts` | Task 32 |
| `hooks/useProject.ts` | Task 32 |
| `components/layout/TopBar.tsx` | Task 33 |
| `components/layout/Sidebar.tsx` | Task 33 |
| `components/layout/MainPanel.tsx` | Task 34 |
| `components/layout/DetailPanel.tsx` | Task 34 |
| `components/layout/TerminalPanel.tsx` | Task 34 |
| `components/task/TaskTimeline.tsx` | Task 35 |
| `components/task/TaskCard.tsx` | Task 35 |
| `components/task/TaskCreateDialog.tsx` | Task 35 |
| `components/step/StepList.tsx` | Task 36 |
| `components/step/StepDetail.tsx` | Task 36 |
| `components/step/ApprovalDialog.tsx` | Task 36 |
| `components/common/StatusBadge.tsx` | Task 37 |
| `lib/utils.ts` | Task 5 |

### 설정 파일 매핑

| 파일 | Task |
|------|------|
| `Cargo.toml` | Task 1 (자동 생성), Task 2 (수정) |
| `tauri.conf.json` | Task 1 (자동 생성) |
| `capabilities/default.json` | Task 1 (자동 생성), Task 27 (수정) |
| `package.json` | Task 1 (자동 생성), Task 3 (수정) |
| `tsconfig.json` | Task 1 (자동 생성), Task 5 (수정) |
| `vite.config.ts` | Task 1 (자동 생성), Task 5 (수정) |
| `tailwind.config.ts` | Task 4 |
| `postcss.config.js` | Task 4 |
| `.gitignore` | Task 1 (자동 생성), Task 6 (수정) |

### 누락 확인

- `models/project.rs`: Task 21에서 생성 (설계 문서 Rust 트리에는 없으나 Domain Models에 Project 정의됨 → Task 21에서 처리)
- 설계 문서 리뷰 Finding 1, 2의 트리 불일치: 구현에는 영향 없음 (플랜 기준으로 모든 파일 포함됨)

**결론**: 설계 문서와 플랜에 명시된 모든 파일이 Task에 포함되어 있다.

---

## 실행 요약

| Batch | Tasks | 소요 시간 (추정) | 주요 검증 |
|-------|-------|-----------------|----------|
| 1 | 1-3 | 9분 | `cargo check` + `npm run build` |
| 2 | 4-6 | 10분 | `cargo tauri dev` (Phase 1 전체) |
| 3 | 7-9 | 8분 | `cargo check` |
| 4 | 10-12 | 7분 | `cargo check` |
| 5 | 13-15 | 10분 | `cargo check` |
| 6 | 16-18 | 12분 | `cargo check` (+ 선택적 `cargo test`) |
| 7 | 19-21 | 8분 | `cargo check` (Phase 3 전체) |
| 8 | 22-24 | 13분 | `cargo check` |
| 9 | 25-27 | 9분 | `cargo tauri dev` (Phase 4 전체) |
| 10 | 28-30 | 14분 | `npm run build` |
| 11 | 31-32 | 7분 | `npm run build` (Phase 5 전체) |
| 12 | 33-34 | 9분 | `npm run build` |
| 13 | 35-37 | 12분 | `npm run build` |
| 14 | 38-39 | 7분 | `cargo tauri dev` (전체 통합 검증) |
| **총합** | **39** | **~135분** | |
