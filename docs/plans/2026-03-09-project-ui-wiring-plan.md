# 프로젝트 열기 + UI 연결 -- Strategic Plan

## Overview

MVP 스캐폴딩 완료 후 첫 기능 연결 작업이다.
이미 구현된 hooks/mutations/API 래퍼를 stub 컴포넌트에 연결하고,
Tauri Dialog 플러그인을 추가하여 "프로젝트 열기 → Task 목록 표시 → Task 생성" 플로우를 완성한다.

신규 파일 없이 기존 파일 수정만으로 구성된다 (useProject.ts에 훅 1개 추가 제외).

## Architecture Impact

### 수정 파일 (8개)

| 파일 | 변경 유형 |
|------|-----------|
| `src-tauri/Cargo.toml` | 의존성 추가 (`tauri-plugin-dialog`) |
| `src-tauri/src/lib.rs` | 플러그인 등록 |
| `src-tauri/capabilities/default.json` | 권한 추가 |
| `src/lib/store/uiStore.ts` | 상태 2개 추가 |
| `src/hooks/useProject.ts` | `useOpenProjectWithDialog` 훅 추가 |
| `src/components/layout/TopBar.tsx` | 동적 프로젝트명 + 폴더 열기 버튼 |
| `src/components/layout/Sidebar.tsx` | 최근 프로젝트 목록 렌더링 |
| `src/components/layout/MainPanel.tsx` | 프로젝트 유무 분기 + TaskTimeline + TaskCreateDialog |

### 신규 의존성

- Rust: `tauri-plugin-dialog = "2"`
- npm: `@tauri-apps/plugin-dialog`

## Phase 구분

### Phase 1: 인프라 (Dialog 플러그인 + Store 확장)

설계 문서 구현 순서 1-3에 해당.

| # | Task | Size | Files |
|---|------|------|-------|
| 1 | `tauri-plugin-dialog` 설치 및 등록 (Cargo.toml, lib.rs, capabilities, npm) | S | 3 + package.json |
| 2 | `uiStore.ts`에 `currentProjectId` / `setCurrentProjectId` 추가 | S | 1 |
| 3 | `useProject.ts`에 `useOpenProjectWithDialog` 훅 추가 | S | 1 |

**검증**: `cargo check` 성공 + `npm run build` 성공

### Phase 2: 컴포넌트 연결 (TopBar, Sidebar, MainPanel)

설계 문서 구현 순서 4-6에 해당.

| # | Task | Size | Files |
|---|------|------|-------|
| 4 | `TopBar.tsx` -- 동적 프로젝트명 표시 + 폴더 열기 버튼 | S | 1 |
| 5 | `Sidebar.tsx` -- `useRecentProjects()` 렌더링 + 프로젝트 선택 | S | 1 |
| 6 | `MainPanel.tsx` -- 분기 로직 + `TaskTimeline` + `[+ New Task]` 버튼 + `TaskCreateDialog` 연결 | M | 1 |

**검증**: `npm run build` 성공

### Phase 3: TaskCreateDialog 연결 + 통합 검증

설계 문서 구현 순서 7에 해당.

| # | Task | Size | Files |
|---|------|------|-------|
| 7 | `TaskCreateDialog.tsx` -- `useCreateTask` mutation 연결 + Policy 동적 로드 | S | 1 |
| 8 | 통합 검증 (`cargo tauri dev`로 전체 플로우 확인) | S | 0 |

**검증**: `cargo check` + `npm run build` + `cargo tauri dev` 실행 후 UI 플로우 수동 확인

## Verification Strategy

### 자동 검증 (매 Phase 완료 시)

```bash
# Rust 빌드
cd src-tauri && cargo check

# TypeScript 빌드
npm run build
```

### 수동 검증 (Phase 3 완료 후)

`cargo tauri dev` 실행 후:

1. 앱 시작 시 Welcome 화면 ("프로젝트를 열어주세요") 표시 확인
2. [폴더 열기] 버튼 → OS 디렉토리 선택 다이얼로그 표시 확인
3. 폴더 선택 후 → TopBar 프로젝트명 변경 + Sidebar 목록 갱신 확인
4. [+ New Task] → TaskCreateDialog 표시 → Policy 목록 로드 확인
5. Task 생성 후 → TaskTimeline에 새 TaskCard 표시 확인
6. Sidebar에서 다른 프로젝트 클릭 → 프로젝트 전환 확인

## Rollback Plan

- **Phase 1 실패**: `tauri-plugin-dialog` 관련 변경 revert. Store 확장은 독립적이므로 개별 revert 가능.
- **Phase 2-3 실패**: 컴포넌트 변경만 revert. Phase 1 인프라는 유지. 각 컴포넌트가 독립적이므로 파일 단위 revert 가능.
- **전체 실패**: 설계 문서의 구현 순서를 따르므로, 마지막 성공 Task까지만 유지하고 나머지 revert.

Phase 단위 커밋을 권장한다.
