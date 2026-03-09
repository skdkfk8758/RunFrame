# 프로젝트 열기 + UI 연결 -- 세부 태스크

설계 문서: `2026-03-09-project-ui-wiring-design.md`

---

## Batch 1: 인프라 (Dialog 플러그인 + Store + Hook)

### Task 1: tauri-plugin-dialog 설치 및 등록 (~5분)

**파일:**
- `src-tauri/Cargo.toml` -- `tauri-plugin-dialog = "2"` 의존성 추가
- `src-tauri/src/lib.rs` -- `.plugin(tauri_plugin_dialog::init())` 추가 (opener 다음 줄)
- `src-tauri/capabilities/default.json` -- `"dialog:default"` 권한 추가

**npm:**
```bash
npm add @tauri-apps/plugin-dialog
```

**검증:**
```bash
cd src-tauri && cargo check
```

### Task 2: uiStore에 currentProjectId 추가 (~2분)

**파일:** `src/lib/store/uiStore.ts`

**변경:**
- `UIState` 인터페이스에 `currentProjectId: string | null` + `setCurrentProjectId: (id: string | null) => void` 추가
- `create` 초기값에 `currentProjectId: null`, setter 추가

**검증:**
```bash
npm run build
```

### Task 3: useOpenProjectWithDialog 훅 추가 (~3분)

**파일:** `src/hooks/useProject.ts`

**변경:**
- `open` from `@tauri-apps/plugin-dialog` import
- `useUIStore` import
- `useOpenProjectWithDialog()` 함수 추가: Dialog 열기 -> 경로 선택 -> `useOpenProject().mutate(path)` -> `onSuccess`에서 `setCurrentProjectId(project.project_id)` 호출
- 반환값: `{ openWithDialog, isPending }`

**검증:**
```bash
npm run build
```

---

## Batch 2: 레이아웃 컴포넌트 연결 (TopBar, Sidebar)

### Task 4: TopBar -- 동적 프로젝트명 + 폴더 열기 버튼 (~3분)

**파일:** `src/components/layout/TopBar.tsx`

**변경:**
- `useUIStore`에서 `currentProjectId` 읽기
- `useRecentProjects()`로 프로젝트 목록 가져와서 `currentProjectId`로 현재 프로젝트명 조회
- 정적 `"myproject"` -> `project?.name ?? "No Project"` 로 교체
- `useOpenProjectWithDialog()` 사용하는 [폴더 열기] 버튼 추가 (기존 `<span>` 뒤에 배치)

**검증:**
```bash
npm run build
```

### Task 5: Sidebar -- 최근 프로젝트 목록 렌더링 (~4분)

**파일:** `src/components/layout/Sidebar.tsx`

**변경:**
- `useRecentProjects()` import 및 호출
- `useOpenProject()` + `useUIStore`의 `setCurrentProjectId` import
- 기존 `menuItems` 위에 "Recent Projects" 섹션 추가
- 각 프로젝트 클릭 시 `openProject.mutate(project.path, { onSuccess: (p) => setCurrentProjectId(p.project_id) })`
- `currentProjectId`와 비교하여 활성 프로젝트 하이라이트 (기존 `cn` 유틸 활용)

**검증:**
```bash
npm run build
```

### Task 6: MainPanel -- 분기 로직 + TaskTimeline + TaskCreateDialog (~5분)

**파일:** `src/components/layout/MainPanel.tsx`

**변경:**
- `useUIStore`에서 `currentProjectId` 읽기
- `currentProjectId === null`: Welcome 화면 표시 + `useOpenProjectWithDialog()` 버튼
- `currentProjectId !== null`:
  - `useTaskList(currentProjectId)` 호출 -> `TaskTimeline`에 `tasks` 전달
  - `[+ New Task]` 버튼 추가 (상단)
  - `useState`로 `dialogOpen` 관리
  - `TaskCreateDialog` 렌더링 (`open={dialogOpen}`, `onClose`, `onCreate` 연결)
  - `onCreate`에서 `useCreateTask().mutate({ projectId: currentProjectId, title, objective, policyId })`

**검증:**
```bash
npm run build
```

---

## Batch 3: TaskCreateDialog 연결 + 통합 검증

### Task 7: TaskCreateDialog -- Policy 동적 로드 + mutation 연결 (~4분)

**파일:** `src/components/task/TaskCreateDialog.tsx`

**변경:**
- `useQuery` + `policyQueries.list()` import -> Policy 목록 동적 로드
- 하드코딩된 `<option value="default">default</option>` -> `policies.map(p => <option>)` 으로 교체
- Policy 로딩 중 `<option disabled>Loading...</option>` 표시
- `policyId` 초기값을 `policies?.[0]?.policy_id ?? ""` 로 변경 (useEffect)
- mutation `isPending` 동안 Create 버튼 비활성화 (`disabled` + 스타일)

**검증:**
```bash
npm run build
```

### Task 8: 빌드 검증 + 수동 플로우 테스트 (~5분)

**파일:** 수정 없음

**검증:**
```bash
cd src-tauri && cargo check
npm run build
cargo tauri dev
```

**수동 확인 체크리스트:**
1. 앱 시작 -> Welcome 화면 ("프로젝트를 열어주세요") 표시
2. [폴더 열기] -> OS 다이얼로그 -> 폴더 선택 -> TopBar 프로젝트명 변경
3. Sidebar 최근 프로젝트 목록 갱신
4. [+ New Task] -> TaskCreateDialog -> Policy 목록 로드
5. Task 생성 -> TaskTimeline에 TaskCard 표시
6. Sidebar에서 다른 프로젝트 클릭 -> 프로젝트 전환

---

## 요약

| Batch | Tasks | 예상 시간 | 검증 |
|-------|-------|-----------|------|
| 1 | Task 1-3 (인프라) | ~10분 | `cargo check` + `npm run build` |
| 2 | Task 4-6 (컴포넌트) | ~12분 | `npm run build` |
| 3 | Task 7-8 (Dialog + 통합) | ~9분 | `cargo check` + `npm run build` + `cargo tauri dev` |

Phase 단위 커밋 권장. 총 8 Tasks, 예상 ~31분.
