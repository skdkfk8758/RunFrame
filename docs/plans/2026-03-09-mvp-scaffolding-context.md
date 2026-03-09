# MVP Scaffolding -- Context & Decisions

## Background

Runframe는 AI 코딩 에이전트(Claude Code, Codex CLI)를 프로젝트 단위 작업으로 실행하고,
승인/변경/테스트/기록을 추적하는 데스크톱 워크스페이스 앱이다.

현재 프로젝트는 git init만 된 빈 디렉토리이며,
이 MVP 스캐폴딩은 앱의 첫 번째 코드를 작성하는 작업이다.
실제 실행 로직 없이 구조/타입/인터페이스만 stub으로 구현하여
이후 기능 구현의 기반을 마련한다.

디자인 문서에서 Layer-First + cc-switch 참조형 하이브리드 아키텍처가 승인되었다.

## Key Decisions

| Decision | Rationale | Alternatives Considered |
|----------|-----------|------------------------|
| `create-tauri-app`으로 프로젝트 생성 | 공식 템플릿 사용으로 설정 오류 최소화. Tauri 2 최신 stable 기준 | 수동 프로젝트 구성 -- 설정 누락 리스크 |
| rusqlite (bundled) 직접 사용 | Repository 패턴으로 완전한 마이그레이션/트랜잭션 제어 | tauri-plugin-sql -- 마이그레이션 제어 불충분. sqlx -- async 불필요, 복잡도 증가 |
| Zustand = UI-only, TanStack Query = DB 데이터 | 역할 분리 명확. Zustand는 selectedTaskId, sidebarOpen 등 UI 상태만 관리. TanStack Query는 Task/Step 데이터 캐싱/뮤테이션 담당 | Zustand 단독 -- 캐시 무효화/재조회 직접 구현 필요. Redux Toolkit Query -- 과잉 |
| Provider enum match (registry 제거) | Provider가 2개(claude-code, codex-cli)뿐인 MVP에서 registry는 과잉. enum match로 충분 | provider_registry HashMap -- 동적 등록 불필요 |
| Step에 cancelled 상태 추가 | Task 취소 시 하위 Step cascade를 명시적으로 표현. done/failed Step은 이력 보존 | cancelled 없이 삭제 -- 이력 손실 |
| shadcn/ui + Tailwind CSS | cc-switch/opcode/codexia 참조 프로젝트와 동일한 UI 스택. 컴포넌트 복사 방식으로 커스터마이징 자유도 높음 | MUI -- 번들 크기, Tauri와의 궁합 미검증. Headless UI -- 스타일 직접 작성 부담 |
| Phase 단위 커밋 | 각 Phase가 독립적으로 빌드/검증 가능. 문제 발생 시 Phase 단위 revert | Task 단위 커밋 -- 너무 세분화. 전체 완료 후 단일 커밋 -- revert 불가 |
| stub에서도 정확한 타입 시그니처 | 이후 구현 시 내부 로직만 교체하면 되도록. 시그니처 변경은 IPC 양쪽 수정 필요 | 간단한 String 반환 후 나중에 타입 변경 -- 재작성 범위 증가 |
| DDD-Lite 적용 (dao → repository) | Aggregate Root(Task→Step 소유), Repository trait으로 테스트 가능성 확보. 풀 DDD의 과잉 레이어(Domain Event, Application Service)는 배제 | 풀 DDD -- MVP에서 보일러플레이트 과다. Rust+DDD 레퍼런스 부족. 순수 Layer-First -- Repository trait 없으면 테스트 시 SQLite 직접 의존 |
| 배포 초기 설정 | `tauri.conf.json`의 `identifier`(역도메인)와 `version`(semver)을 초기에 올바르게 설정. 이후 코드 서명/CI/CD 추가 시 재설정 불필요 | 나중에 설정 -- identifier 변경 시 기존 사용자 데이터 경로 변경 위험 |

## Technical Context

### 현재 코드베이스 패턴

빈 프로젝트이므로 기존 패턴은 없다.
cc-switch 프로젝트의 Repository 패턴과 Layer-First 구조를 참조한다.
DDD-Lite를 적용하여 models/에 Aggregate 불변량 로직과 Repository trait을 정의하고,
database/repository/에 SQLite 구현체(Sqlite*Repository)를 배치한다.
풀 DDD의 Domain Event, Application Service 레이어는 만들지 않는다.

### API 계약 (IPC 인터페이스)

모든 IPC 커맨드는 `Result<T, String>` 형태로 반환한다.
Tauri 2에서 커맨드 에러는 `String`으로 직렬화되어야 하므로
`src-tauri/src/error.rs`에 `AppError` enum을 `thiserror`로 정의하고
`impl From<AppError> for String`을 구현한다.
이 에러 타입은 모든 commands/ 파일에서 공통으로 사용한다.

프론트엔드에서는 `@tauri-apps/api`의 `invoke` 함수로 호출하며,
`src/lib/api/` 래퍼가 타입 안전성을 제공한다.

### Tauri 2 Capabilities (IPC 권한)

Tauri 2에서는 `src-tauri/capabilities/default.json`에 IPC 커맨드 접근 권한을 JSON으로 정의해야 한다.
`create-tauri-app`이 기본 capabilities 파일을 생성하지만, 커스텀 커맨드(list_tasks, create_task 등)에 대한 권한은
별도로 추가해야 한다. capabilities 파일 없이는 프론트엔드에서 invoke 호출 시 권한 거부 에러가 발생한다.

### Tauri State 관리

`Database` 구조체를 `tauri::State`로 관리한다.
`Mutex<Connection>`을 사용하여 단일 커넥션을 공유한다.
MVP에서는 단일 윈도우/단일 스레드 접근이므로 충분하다.

DB 경로 결정 시 Tauri 2의 `Manager::path()` API를 사용한다:
`app_handle.path().app_data_dir()` (v1의 `tauri::api::path::app_data_dir()`는 제거됨).

`Builder::setup()` 클로저 내에서 `app.manage(Database::new(...))` 호출로 State를 등록한다.
이 등록은 Phase 3(Task 14)에서 수행하며, Phase 4(Task 26)에서는 커맨드 등록만 추가한다.

```
pub struct Database {
    pub conn: Mutex<Connection>,
}
```

### 마이그레이션 전략

`database/migration.rs`에서 버전 기반 마이그레이션을 구현한다.
`_migrations` 메타 테이블로 적용된 버전을 추적하며,
앱 시작 시 자동으로 미적용 마이그레이션을 순차 실행한다.

### 성능 제약

MVP 스캐폴딩에서는 성능 최적화가 필요 없다.
stub 데이터 반환이므로 모든 응답은 즉시 반환된다.

### 보안 고려사항

- Tauri 2의 권한 시스템(capabilities)을 기본 설정으로 사용
- IPC 커맨드는 로컬 앱 내부 통신이므로 인증 불필요
- SQLite DB는 앱 데이터 디렉토리에 생성 (OS별 기본 경로)
- Provider CLI 경로는 하드코딩하지 않고 설정으로 관리 (이후 구현)

## Open Questions

1. **Tauri 2 최신 stable 버전 확인 필요** -- `create-tauri-app` 실행 시점의 최신 버전을 사용하되, beta/rc는 피한다. 현재 Tauri 2.x stable이 출시되어 있으므로 문제 없을 것으로 예상.

2. **shadcn/ui 초기화 방식** -- `npx shadcn-ui@latest init` 실행 시 Tauri 프로젝트 구조와 충돌 가능성. 충돌 시 수동 설정으로 전환. Task 4(Tailwind)와 Task 5(shadcn/ui)로 분리하여 리스크 격리.

3. ~~**SQLite DB 파일 경로**~~ -- **해결됨**: Tauri 2에서는 `app_handle.path().app_data_dir()` 사용 (`Manager` trait의 `path()` 메서드). v1의 `tauri::api::path::app_data_dir()`는 제거되었음.

4. **TypeScript 타입과 Rust struct의 동기화 방안** -- MVP에서는 수동 동기화. 이후 `ts-rs` 또는 `specta` 같은 자동 생성 도구 도입 검토.
