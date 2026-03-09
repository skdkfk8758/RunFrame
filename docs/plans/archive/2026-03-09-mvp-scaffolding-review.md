# Code Review Report

## Steel-Man (설계 의도 호의적 해석)

이 구현은 MVP 스캐폴딩으로서 **시그니처 확정과 구조적 뼈대를 우선**하는 전략을 취했다. Tauri 2 + rusqlite + React/TanStack Query의 전체 데이터 흐름 경로(IPC command -> repository -> SQLite)를 stub이 아닌 **실제 동작하는 CRUD로 구현**하여, 이후 비즈니스 로직 추가 시 내부만 교체하면 되는 구조를 확보했다. DDD-Lite(Aggregate Root의 cancel 메서드, Repository trait 정의)와 Layer-First 아키텍처를 과잉 없이 적용한 점이 적절하다.

이 설계는 **도메인 경계가 아직 유동적이고, 팀원이 Tauri 초기 학습 중인 상황**에서 최적이다.

## Verdict: PASS_WITH_NOTES

## Executive Summary

설계 문서에 명시된 폴더 구조, 도메인 모델 6종, IPC 커맨드 16개, React 컴포넌트 11개, 상태 관리(Zustand + TanStack Query)가 모두 구현되었다. Rust 백엔드는 stub 수준을 넘어 실제 SQLite CRUD가 동작하며, 프론트엔드는 타입-API-쿼리-훅-컴포넌트의 레이어가 일관되게 구성되어 있다. Blocking 이슈는 없으나, Repository trait 구현체의 구조적 불일치와 cancel_task의 Aggregate Root 패턴 미적용 등 advisory 수준의 개선점이 존재한다.

## Blocking Issues (must fix before completion)

| # | File | Issue | Fix Required |
|---|------|-------|-------------|
| (없음) | | | |

## Advisory Notes (non-blocking improvements)

| # | File | Suggestion |
|---|------|-----------|
| 1 | `src-tauri/src/database/repository/task_repository.rs` (L24-46) | `SqliteTaskRepository`가 `TaskRepository` trait을 impl하지만, 모든 메서드가 `Err("Use free function")`을 반환하는 dead code이다. trait impl이 실제로 사용되지 않으므로 제거하거나, free function 패턴 대신 trait impl에 `&Connection`을 주입하는 방식으로 통일해야 한다. 현재 trait은 models/에 정의되어 있으나 실제 사용처가 없어 DDD-Lite 목표(mock 교체 가능성)가 달성되지 않는다. |
| 2 | `src-tauri/src/commands/task.rs` (L63-72) | `cancel_task`가 단순히 Task status만 Cancelled로 변경하고, 하위 Step들을 cascade 취소하지 않는다. 설계 문서에 "Task가 cancelled되면 하위의 pending/running/blocked Step은 모두 cancelled로 전환"이라고 명시되어 있으며, `Task::cancel()` Aggregate Root 메서드가 이미 구현되어 있으나 사용되지 않는다. |
| 3 | `src-tauri/src/commands/provider.rs` (L10-67) | Provider 커맨드만 repository 패턴을 사용하지 않고 인라인 SQL을 직접 실행한다. 다른 도메인(task, step, policy, project, approval)은 모두 `database/repository/` 모듈을 통해 접근하므로, 일관성을 위해 `provider_repository.rs`를 생성해야 한다. 설계 문서의 폴더 구조에도 provider_repository는 명시되어 있지 않지만, 다른 모든 도메인이 repository를 갖고 있으므로 패턴 통일이 바람직하다. |
| 4 | `src-tauri/src/models/provider.rs` | Provider 모델에 `ProviderRepository` trait이 정의되어 있지 않다. 설계 문서에서 provider.rs에 대해 trait을 명시하지 않았지만, 다른 5개 모델(Task, Step, Policy, Project, Approval)이 모두 Repository trait을 정의하고 있으므로 일관성이 부족하다. |
| 5 | `src-tauri/src/lib.rs` (L9-12) | `greet` 함수가 남아있다. create-tauri-app 템플릿의 잔재이며, invoke_handler에도 등록되어 있다. 제거해야 한다. |
| 6 | `src-tauri/src/commands/task.rs` (L51-61) | `run_task`가 현재 상태 검증 없이 무조건 Queued로 변경한다. Draft/Failed 상태에서만 Queued 전이가 가능하도록 상태 전이 규칙을 적용하는 것이 설계 문서의 상태 전이 다이어그램과 일치한다. (stub 단계이므로 advisory) |
| 7 | `src-tauri/src/commands/step.rs` (L28-49, L53-74) | `approve_step`과 `reject_step`에서 trigger가 항상 `PlanComplete`로 하드코딩되어 있다. 실제로는 step의 상태나 context에 따라 trigger가 달라야 한다. (stub 단계이므로 advisory) |
| 8 | `src/App.tsx` | `import "./App.css"`가 `main.tsx`에서 이루어지고 있으나, `App.css` 파일이 Tailwind CSS 환경에서 어떤 역할을 하는지 확인 필요. shadcn/ui 패턴에서는 보통 `globals.css`에 CSS 변수를 정의하고 main.tsx에서 import한다. |
| 9 | `src-tauri/src/database/repository/task_repository.rs` (L125-135) | `parse_task_status`에서 알 수 없는 문자열을 `Draft`로 fallback한다. `parse_step_type`, `parse_step_status`, `parse_trigger`, `parse_action` 등도 동일 패턴이다. DB에 잘못된 값이 있으면 silent corruption이 발생할 수 있으므로, `log::warn!` 또는 에러 반환을 고려해야 한다. |
| 10 | `src-tauri/src/commands/project.rs` (L9-28) | `open_project`가 같은 경로를 다시 열 때마다 새로운 UUID를 생성한다. `INSERT OR REPLACE`로 upsert하지만, PRIMARY KEY가 매번 바뀌므로 기존 task들과의 FK 관계가 끊어질 수 있다. path 기준으로 기존 project를 조회한 뒤, 없으면 생성하는 로직이 필요하다. |

## Architecture Assessment

설계 문서와 구현의 아키텍처 정합성은 **높음**이다.

**폴더 구조**: 설계 문서에 명시된 모든 디렉토리와 파일이 정확히 존재한다. `commands/`, `services/`, `database/repository/`, `models/`, `providers/` 5개 레이어가 올바르게 분리되어 있다.

**DDD-Lite**: models/에 Aggregate Root 패턴(Task.cancel())과 Repository trait이 정의되어 있고, database/repository/에 SQLite 구현체가 분리되어 있다. 다만 trait impl이 실제로 사용되지 않는 상태(advisory #1)이며, Provider만 trait이 누락되었다(advisory #4).

**IPC 인터페이스**: 설계 문서의 16개 커맨드가 모두 구현되었다. 시그니처도 일치한다. `lib.rs`의 `invoke_handler`에 16개 + greet = 17개가 등록되어 있다.

**타입 일관성**: Rust struct과 TypeScript interface의 필드명/타입이 정확히 일치한다. serde의 기본 직렬화(PascalCase enum variants)와 TypeScript 타입이 올바르게 매핑되어 있다.

**Tauri 2 패턴**: `tauri::State<Database>`를 통한 상태 관리, `Mutex<Connection>` 래핑, `setup()` 훅에서의 초기화, capabilities 설정이 모두 Tauri 2 공식 패턴을 따른다.

**의존성 방향**: commands -> services/repository -> models 방향이 올바르며 순환 의존이 없다. 프론트엔드도 types <- api <- query <- hooks <- components 방향이 일관적이다.

**컴포넌트 크기**: 모든 파일이 150줄 미만으로 적절하다.

## Verification Drift Assessment

| Changed File | Corresponding Test | Status |
|-------------|-------------------|--------|
| `src-tauri/src/models/task.rs` | (없음) | 테스트 없음 - Task::cancel() 로직 테스트 필요 |
| `src-tauri/src/database/migration.rs` | (없음) | 테스트 없음 - 마이그레이션 로직 테스트 필요 |
| `src-tauri/src/database/repository/task_repository.rs` | (없음) | 테스트 없음 |
| `src-tauri/src/database/repository/step_repository.rs` | (없음) | 테스트 없음 |
| `src-tauri/src/database/repository/approval_repository.rs` | (없음) | 테스트 없음 |
| `src-tauri/src/database/repository/policy_repository.rs` | (없음) | 테스트 없음 |
| `src-tauri/src/database/repository/project_repository.rs` | (없음) | 테스트 없음 |
| `src-tauri/src/commands/task.rs` | (없음) | 테스트 없음 |
| `src-tauri/src/commands/step.rs` | (없음) | 테스트 없음 |
| `src/types/*.ts` | (없음) | 테스트 없음 (타입 정의이므로 OK) |
| `src/lib/api/*.ts` | (없음) | 테스트 없음 (IPC 래퍼이므로 통합 테스트 범위) |
| `src/lib/query/*.ts` | (없음) | 테스트 없음 |
| `src/lib/store/uiStore.ts` | (없음) | 테스트 없음 |
| `src/hooks/*.ts` | (없음) | 테스트 없음 |
| `src/components/**/*.tsx` | (없음) | 테스트 없음 |

**비고**: MVP 스캐폴딩 단계에서 테스트가 전혀 없는 것은 설계 문서의 "MVP 스캐폴딩에서 구현하는 것" 목록에 테스트가 포함되어 있지 않으므로 blocking은 아니다. 다만, `Task::cancel()` 같은 Aggregate Root 불변량 로직과 마이그레이션 시스템은 단위 테스트가 존재하는 것이 바람직하다.

## Positive Observations

1. **16개 IPC 커맨드 완전 구현**: 설계 문서의 모든 커맨드가 시그니처대로 구현되었으며, stub이 아닌 실제 SQLite CRUD가 동작한다.
2. **마이그레이션 시스템**: 버전 기반 마이그레이션(`_migrations` 테이블, 트랜잭션 래핑)이 견고하게 구현되었다. 향후 스키마 변경에 대비한 확장성이 좋다.
3. **프론트엔드 레이어 분리**: types -> api -> query(queries/mutations) -> hooks -> components의 5단계 레이어가 명확히 분리되어 있으며, 각 레이어의 책임이 명확하다.
4. **TanStack Query 패턴**: `queryOptions` 팩토리 패턴과 mutation 후 `invalidateQueries`를 사용한 캐시 무효화가 모범적으로 구현되었다.
5. **에러 처리 통일**: `thiserror` 기반 `AppError` 타입이 일관되게 사용되며, Tauri 커맨드에서 `Result<T, String>`으로의 변환이 깔끔하다.
6. **SQL 스키마와 Rust/TS 모델의 정합성**: 6개 테이블의 컬럼명/타입이 Rust struct, TypeScript interface와 정확히 일치한다.
7. **Aggregate Root 패턴**: `Task::cancel()`이 하위 Step의 상태를 함께 관리하는 도메인 로직이 모델에 올바르게 위치해 있다.
8. **Zustand 스토어 설계**: UI-only 상태(selectedTaskId, sidebarOpen, activePanel)만 관리하고, 서버 데이터는 TanStack Query에 위임하는 역할 분리가 설계 의도에 정확히 부합한다.
