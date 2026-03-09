# 프로젝트 열기 + UI 연결 설계

## 1. 현재 코드 분석

### 이미 구현된 레이어 (연결만 하면 됨)

| 레이어 | 파일 | 상태 |
|--------|------|------|
| **Types** | `src/types/project.ts`, `task.ts`, `policy.ts` | 완료 |
| **API** | `src/lib/api/projects.ts` (`openProject`, `listRecentProjects`) | 완료 |
| **API** | `src/lib/api/tasks.ts` (`createTask`, `listTasks`, `getTask`, `runTask`, `cancelTask`) | 완료 |
| **API** | `src/lib/api/policies.ts` (`listPolicies`) | 완료 |
| **Queries** | `src/lib/query/queries.ts` (`projectQueries.recent`, `taskQueries.list/detail`, `policyQueries.list`) | 완료 |
| **Mutations** | `src/lib/query/mutations.ts` (`useOpenProjectMutation`, `useCreateTaskMutation`) | 완료 |
| **Hooks** | `src/hooks/useProject.ts` (`useRecentProjects`, `useOpenProject`) | 완료 |
| **Hooks** | `src/hooks/useTask.ts` (`useTaskList`, `useCreateTask`) | 완료 |
| **Store** | `src/lib/store/uiStore.ts` (`selectedTaskId`, `setSelectedTaskId`) | 완료 |
| **Backend** | `src-tauri/src/commands/project.rs` (`open_project`, `list_recent_projects`) | 완료 |
| **Components** | `TaskCard`, `TaskTimeline`, `TaskCreateDialog`, `StatusBadge` | Stub (Props 인터페이스 완료, 연결만 필요) |
| **Layout** | `TopBar`, `Sidebar`, `MainPanel` | Stub (정적 텍스트) |

### Zustand Store 확장 필요 사항

현재 `uiStore`에 `currentProjectId`가 없음. 프로젝트를 열었을 때 어떤 프로젝트가 활성 상태인지 추적해야 함.

```typescript
// uiStore에 추가할 상태
currentProjectId: string | null;
setCurrentProjectId: (id: string | null) => void;
```

### 누락된 부분

1. **Tauri 2 Dialog 플러그인** - 디렉토리 선택 UI (미설치)
2. **uiStore에 currentProjectId** - 프로젝트 선택 상태 관리
3. **컴포넌트 ↔ Hook 연결** - 모든 컴포넌트가 현재 stub

---

## 2. UI 플로우 정의

### 플로우 A: 앱 최초 실행 (프로젝트 없음)

```
App 마운트
  → useRecentProjects() 호출 → 빈 배열 반환
  → MainPanel: "프로젝트를 열어주세요" + [폴더 열기] 버튼 표시
  → TopBar: 프로젝트명 = "No Project"
  → Sidebar: 최근 프로젝트 목록 비어있음
```

### 플로우 B: 프로젝트 열기

```
사용자가 [폴더 열기] 버튼 클릭 (TopBar 또는 MainPanel)
  → Tauri Dialog: open({ directory: true }) 호출
  → 사용자가 폴더 선택 → path 반환
  → useOpenProject().mutate(path) 호출
    → IPC: open_project(path) → SQLite 저장 → Project 반환
    → onSuccess: setCurrentProjectId(project.project_id)
    → TanStack Query: ["projects"] 캐시 무효화
  → TopBar: 프로젝트명 업데이트
  → Sidebar: 최근 프로젝트 목록 갱신
  → MainPanel: Task 목록 표시 (useTaskList(projectId))
```

### 플로우 C: 최근 프로젝트에서 선택

```
Sidebar에서 최근 프로젝트 클릭
  → useOpenProject().mutate(project.path) 호출
  → (이후 플로우 B와 동일)
```

### 플로우 D: Task 생성

```
사용자가 [+ New Task] 버튼 클릭 (MainPanel 상단)
  → TaskCreateDialog 열림 (open=true)
  → Policy 목록: usePolicyList() → <select> 렌더링
  → 사용자가 Title, Objective, Policy 입력 후 [Create] 클릭
  → useCreateTask().mutate({ projectId, title, objective, policyId })
    → IPC: create_task → SQLite 저장 → Task 반환
    → onSuccess: ["tasks"] 캐시 무효화 → TaskTimeline 자동 갱신
  → Dialog 닫힘
```

### 플로우 E: Task 선택/조회

```
TaskTimeline에서 TaskCard 클릭
  → setSelectedTaskId(task.task_id) (이미 TaskTimeline에 구현됨)
  → DetailPanel: useTask(selectedTaskId) → Task 상세 표시
```

---

## 3. 변경 파일 목록

### 3-1. 신규 설치 (tauri-plugin-dialog)

| 대상 | 변경 내용 |
|------|-----------|
| `src-tauri/Cargo.toml` | `tauri-plugin-dialog = "2"` 추가 |
| `package.json` | `@tauri-apps/plugin-dialog` 추가 |
| `src-tauri/src/lib.rs` | `.plugin(tauri_plugin_dialog::init())` 추가 |
| `src-tauri/capabilities/default.json` | `"dialog:default"` 권한 추가 |

### 3-2. Zustand Store 확장

| 파일 | 변경 내용 |
|------|-----------|
| `src/lib/store/uiStore.ts` | `currentProjectId`, `setCurrentProjectId` 추가 |

### 3-3. 컴포넌트 수정 (기존 파일만 수정, 신규 파일 없음)

| 파일 | 변경 내용 |
|------|-----------|
| `src/components/layout/TopBar.tsx` | 프로젝트명 동적 표시, [폴더 열기] 버튼 추가. `useUIStore`에서 `currentProjectId` 읽고, 프로젝트 정보 표시 |
| `src/components/layout/Sidebar.tsx` | 최근 프로젝트 목록(`useRecentProjects()`) 렌더링, 프로젝트 클릭 시 `useOpenProject()` 호출 |
| `src/components/layout/MainPanel.tsx` | `currentProjectId` 유무에 따라 분기: 없으면 Welcome 화면 + [폴더 열기], 있으면 `useTaskList(projectId)` → `TaskTimeline` 렌더링 + [+ New Task] 버튼 + `TaskCreateDialog` |
| `src/components/task/TaskCreateDialog.tsx` | `onCreate` 콜백에서 `useCreateTask().mutate()` 연결, Policy 목록을 `usePolicyList()`에서 동적 로드 |

### 3-4. Hooks 추가 (기존 파일에 추가)

| 파일 | 변경 내용 |
|------|-----------|
| `src/hooks/useProject.ts` | `useOpenProjectWithDialog()` 훅 추가 - Dialog 열기 + openProject 뮤테이션 + currentProjectId 설정을 하나로 묶는 편의 훅 |

---

## 4. Tauri 2 파일 다이얼로그 (tauri-plugin-dialog)

### 설치

**Rust (Cargo.toml):**
```toml
[dependencies]
tauri-plugin-dialog = "2"
```

**JavaScript:**
```sh
npm add @tauri-apps/plugin-dialog
```

### 플러그인 등록 (src-tauri/src/lib.rs)

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())  // 추가
    // ...
```

### 권한 설정 (src-tauri/capabilities/default.json)

```json
{
  "permissions": [
    "core:default",
    "opener:default",
    "dialog:default"
  ]
}
```

### 프론트엔드 사용법

```typescript
import { open } from '@tauri-apps/plugin-dialog';

// 디렉토리 선택 다이얼로그
const selectedDir = await open({
  directory: true,
  title: '프로젝트 폴더 선택',
});

// selectedDir: string | null (사용자가 취소하면 null)
if (selectedDir) {
  // openProject 뮤테이션 호출
}
```

### 편의 훅 설계 (useOpenProjectWithDialog)

```typescript
// src/hooks/useProject.ts에 추가

import { open } from '@tauri-apps/plugin-dialog';

export function useOpenProjectWithDialog() {
  const openProject = useOpenProject();
  const setCurrentProjectId = useUIStore((s) => s.setCurrentProjectId);

  const openWithDialog = async () => {
    const selectedDir = await open({
      directory: true,
      title: '프로젝트 폴더 선택',
    });

    if (!selectedDir) return; // 사용자가 취소

    openProject.mutate(selectedDir, {
      onSuccess: (project) => {
        setCurrentProjectId(project.project_id);
      },
    });
  };

  return {
    openWithDialog,
    isPending: openProject.isPending,
  };
}
```

---

## 5. 컴포넌트별 상세 변경 사항

### TopBar.tsx

```
변경 전: 정적 텍스트 "myproject"
변경 후:
- currentProjectId가 있으면 → 프로젝트명 표시
- currentProjectId가 없으면 → "No Project"
- [폴더 열기] 아이콘 버튼 추가 (useOpenProjectWithDialog 사용)
- 프로젝트명은 useRecentProjects()에서 currentProjectId로 찾거나,
  별도 상태로 Project 객체를 저장
```

### Sidebar.tsx

```
변경 전: 정적 메뉴 (Projects, Tasks, Policies, History)
변경 후:
- "Recent Projects" 섹션 추가
- useRecentProjects() → 프로젝트 목록 렌더링
- 각 프로젝트 클릭 → useOpenProject().mutate(project.path) + setCurrentProjectId
- 현재 선택된 프로젝트 하이라이트 (currentProjectId 비교)
```

### MainPanel.tsx

```
변경 전: 정적 텍스트 "Select a task to view timeline"
변경 후:
- currentProjectId 없음:
  - Welcome 화면 + "프로젝트를 열어주세요" + [폴더 열기] 버튼
- currentProjectId 있음:
  - 상단: [+ New Task] 버튼
  - useTaskList(currentProjectId) → TaskTimeline 컴포넌트에 tasks 전달
  - [+ New Task] 클릭 → TaskCreateDialog(open=true)
  - TaskCreateDialog의 onCreate → useCreateTask().mutate()
```

### TaskCreateDialog.tsx

```
변경 전: Policy select가 하드코딩된 "default" 옵션만 있음
변경 후:
- policyQueries.list() (또는 usePolicyList 훅 추가) → 동적 Policy 목록
- onCreate 콜백에 projectId 포함하여 mutation 호출
- Loading/Error 상태 처리 (mutation.isPending 동안 버튼 비활성화)
```

---

## 6. 구현 순서 (권장)

1. **tauri-plugin-dialog 설치 및 등록** (Cargo.toml, package.json, lib.rs, capabilities)
2. **uiStore 확장** (`currentProjectId` 추가)
3. **useProject.ts에 `useOpenProjectWithDialog` 추가**
4. **TopBar 연결** (프로젝트명 표시 + 폴더 열기 버튼)
5. **Sidebar 연결** (최근 프로젝트 목록)
6. **MainPanel 연결** (분기 로직 + TaskTimeline + New Task 버튼)
7. **TaskCreateDialog 연결** (mutation + Policy 동적 로드)

---

## 7. 범위 외 (이번 작업에서 하지 않는 것)

- DetailPanel, TerminalPanel 연결 (다음 단계)
- StepList, StepDetail, ApprovalDialog 연결 (다음 단계)
- Task 실행 (runTask) UI 연결 (다음 단계)
- Provider 설정 UI (다음 단계)
- 에러 토스트/알림 UI (다음 단계)
