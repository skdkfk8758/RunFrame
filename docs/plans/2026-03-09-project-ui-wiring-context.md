# 프로젝트 열기 + UI 연결 -- Context & Decisions

## Background

MVP 스캐폴딩이 완료되어 Tauri IPC 16개 커맨드, Repository 6개, 프론트엔드 전체 레이어(types → api → queries → mutations → hooks)가 stub으로 구현되어 있다.

이번 작업은 stub 컴포넌트(TopBar, Sidebar, MainPanel, TaskCreateDialog)에 이미 구현된 hooks/mutations를 연결하여 "프로젝트 열기 → Task 목록 → Task 생성" 플로우를 동작시킨다.

## Key Decisions

| Decision | Rationale | Alternatives Considered |
|----------|-----------|------------------------|
| `tauri-plugin-dialog` 사용 | Tauri 2 공식 플러그인. OS 네이티브 디렉토리 선택 다이얼로그 제공 | 커스텀 파일 경로 입력 -- UX 열악 |
| `useOpenProjectWithDialog` 편의 훅 | Dialog + mutation + store 업데이트를 하나로 묶어 TopBar/Sidebar/MainPanel에서 재사용 | 각 컴포넌트에서 직접 조합 -- 중복 코드 |
| `currentProjectId`를 Zustand에 저장 | UI 상태(어떤 프로젝트가 활성인가)이므로 uiStore 관할. TanStack Query 캐시와 분리 | URL 파라미터 -- Tauri SPA에서 불필요. TanStack Query에 혼합 -- 역할 혼재 |
| 프로젝트명은 `useRecentProjects()` 캐시에서 조회 | 별도 쿼리 불필요. `currentProjectId`로 캐시된 목록에서 `find()` | 별도 `useProject(id)` 쿼리 -- 불필요한 IPC 호출 |
| TaskCreateDialog에서 Policy 동적 로드 | 이미 `policyQueries.list()`가 구현되어 있음. 하드코딩 제거 | 하드코딩 유지 -- 실제 Policy 추가 시 재작업 |
| MainPanel에서 `currentProjectId` 유무로 분기 | 가장 단순한 조건부 렌더링. Welcome 화면 vs Task 목록 | 라우터 -- SPA 단일 뷰에서 과잉 |

## Technical Context

### 기존 코드 패턴 참조

**Hooks 패턴** (`src/hooks/useProject.ts`):
- TanStack Query의 `useQuery`/`useMutation` 래핑
- 얇은 래퍼로 re-export (예: `useOpenProject()` → `useOpenProjectMutation()`)
- 새 훅 `useOpenProjectWithDialog`도 동일 패턴으로 추가

**Mutations 패턴** (`src/lib/query/mutations.ts`):
- `useMutation` + `useQueryClient`
- `onSuccess`에서 `invalidateQueries({ queryKey: [...] })` 호출
- 에러 처리는 호출부에서 `mutation.isError` 확인

**Store 패턴** (`src/lib/store/uiStore.ts`):
- Zustand `create<UIState>` 단일 스토어
- 각 상태에 대응하는 setter 함수
- 컴포넌트에서 `useUIStore((s) => s.fieldName)` 셀렉터 사용

**컴포넌트 패턴** (기존 stub):
- Props 인터페이스 명시적 정의
- Tailwind CSS 클래스 직접 사용 (shadcn/ui 기본 토큰: `border-border`, `bg-background`, `text-muted-foreground`)
- `cn()` 유틸리티로 조건부 클래스 결합

### Tauri Dialog 플러그인 설정

```
// 플러그인 등록 위치: src-tauri/src/lib.rs
.plugin(tauri_plugin_dialog::init())

// 권한: src-tauri/capabilities/default.json
"dialog:default" 추가

// 프론트엔드 사용:
import { open } from '@tauri-apps/plugin-dialog';
const dir = await open({ directory: true, title: '프로젝트 폴더 선택' });
```

### 데이터 흐름

```
[사용자 클릭] → useOpenProjectWithDialog()
  → open() (Tauri Dialog) → path: string
  → useOpenProject().mutate(path) → IPC: open_project → SQLite 저장
  → onSuccess: setCurrentProjectId(project.project_id)
  → invalidateQueries(["projects"]) → useRecentProjects 자동 갱신
  → MainPanel: useTaskList(currentProjectId) → TaskTimeline 렌더링
```

### 주의사항

- `open()` 반환값이 `null`이면 사용자가 다이얼로그를 취소한 것. 반드시 null 체크 필요.
- `useTaskList(projectId)`는 `projectId`가 빈 문자열이면 안 됨. `currentProjectId`가 null이면 쿼리를 호출하지 않도록 분기.
- `TaskCreateDialog`의 `onCreate` 콜백에 `projectId`를 전달해야 함. 현재 Props 인터페이스에 `projectId`가 없으므로 추가하거나 컴포넌트 내부에서 store 직접 참조.

## Scope Boundary (범위 외)

- DetailPanel, TerminalPanel 연결
- StepList, StepDetail, ApprovalDialog 연결
- Task 실행 (runTask) UI
- Provider 설정 UI
- 에러 토스트/알림 UI
