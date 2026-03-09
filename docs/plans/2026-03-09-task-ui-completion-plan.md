# Task UI Completion -- Strategic Plan

## Overview

RunFrame's backend fully supports Task execution/cancellation and Step workflows, and the frontend already has API wrappers, React hooks (`useRunTask`, `useCancelTask`, `useStepList`), and a completed `StepList` component. However, none of these are wired into the actual UI. This plan connects existing hooks and components to the target files so users can run/cancel tasks, see step lists, view task details, and see which task is selected -- all without any backend changes.

## Architecture Impact

- **Affected layers**: UI store (Zustand), 2 layout components, 2 task components
- **New files**: None. `TaskDetailView` is a local function inside `DetailPanel.tsx`. `SelectedTaskActions` is a local function inside `MainPanel.tsx`.
- **Existing files to modify**: 5
  - `src/lib/store/uiStore.ts` (1-line change)
  - `src/components/layout/MainPanel.tsx` (add ~50 lines)
  - `src/components/layout/DetailPanel.tsx` (add ~50 lines)
  - `src/components/task/TaskTimeline.tsx` (add `selectedTaskId` prop, pass to TaskCard)
  - `src/components/task/TaskCard.tsx` (add `selected` prop, apply highlight class)
- **Dependency changes**: None. All hooks and components already exist

## Implementation Strategy

### Recommended Order

The changes are small and nearly independent, but there is a logical dependency: uiStore fix should land first (Phase 1), then TaskCard/TaskTimeline highlight (Phase 2a), then MainPanel and DetailPanel (Phase 2b). Doing MainPanel before DetailPanel is recommended because it produces the Run/Cancel buttons and StepList that feed into DetailPanel's conditional rendering.

### Risk Areas and Mitigation

| Risk | Mitigation |
|------|-----------|
| `selectedStepId` persists across task switches, showing stale step | Phase 1 fixes this by clearing `selectedStepId` on task change |
| `useStepList(taskId)` called with null taskId | Child component pattern: `SelectedTaskActions` only mounts when `selectedTaskId` is non-null, so `useStepList` always receives a valid string |
| `useTask(taskId)` called with null taskId in DetailPanel | Same pattern: `TaskDetailView` only mounts when `selectedTaskId` is narrowed to `string`, receiving `taskId: string` as prop |
| Redundant `useTask` fetch in MainPanel | Eliminated: use `tasks.find(t => t.task_id === selectedTaskId)` from the existing `useTaskList` data instead of a separate `useTask` call |
| MainPanel vertical overflow from StepList | Nested scroll with `max-h-64 overflow-auto` on StepList container; acceptable for MVP since the outer MainPanel already has `overflow-auto` |
| DetailPanel priority confusion (Task vs Step) | Strict `selectedStepId > selectedTaskId > placeholder` rule |

### Parallel vs Sequential

- Phase 1 (uiStore): Must be first -- other phases depend on the reset behavior
- Phase 2a (TaskCard/TaskTimeline highlight): Independent, can be done in parallel with Phase 2b
- Phase 2b Tasks 3 and 4 (MainPanel, DetailPanel): Can be done in parallel, but sequential is recommended for testing flow end-to-end

### Phase Breakdown

- **Phase 1**: uiStore side-effect -- delivers correct state reset on task switch
- **Phase 2a**: TaskCard selection highlight -- delivers visual feedback on task selection
- **Phase 2b**: MainPanel wiring + DetailPanel conditional -- delivers full user-facing flow

## Task Overview

| # | Phase | Task | Size | Files | Dependencies |
|---|-------|------|------|-------|-------------|
| 1 | 1 | Add `selectedStepId: null` reset inside `setSelectedTaskId` in uiStore | S | 1 | none |
| 2 | 2a | Add `selected` prop to TaskCard with highlight ring; pass `selectedTaskId` through TaskTimeline | S | 2 | none |
| 3 | 2b | Wire Run/Cancel buttons and StepList into MainPanel via child component pattern | M | 1 | Task 1 |
| 4 | 2b | Add TaskDetailView and conditional rendering (Step > Task > placeholder) in DetailPanel | M | 1 | Task 1 |
| 5 | 2b | Manual integration test: full flow verification via `cargo tauri dev` | S | 0 | Tasks 2, 3, 4 |
| 6 | 2b | Run `npm run build` to confirm zero type errors | S | 0 | Tasks 2, 3, 4 |

### Task Details

**Task 1 -- uiStore reset (S)**
- File: `src/lib/store/uiStore.ts`
- Change `setSelectedTaskId: (id) => set({ selectedTaskId: id })` to `setSelectedTaskId: (id) => set({ selectedTaskId: id, selectedStepId: null })`
- Single line change. No new imports.

**Task 2 -- TaskCard selection highlight (S)**
- File 1: `src/components/task/TaskCard.tsx`
  - Add `selected?: boolean` to `TaskCardProps`
  - Apply conditional class: when `selected` is true, add `ring-2 ring-primary` to the outer div
  - Example: `` className={`p-3 border border-border rounded cursor-pointer hover:bg-accent ${selected ? "ring-2 ring-primary" : ""}`} ``
- File 2: `src/components/task/TaskTimeline.tsx`
  - Add `selectedTaskId?: string | null` to `TaskTimelineProps`
  - Pass `selected={task.task_id === selectedTaskId}` to each `<TaskCard>`
  - In MainPanel, pass `selectedTaskId` prop to `<TaskTimeline>` (this is part of Task 3 wiring, but the prop must exist here first)

**Task 3 -- MainPanel wiring (M)**
- File: `src/components/layout/MainPanel.tsx`
- Add imports: `useRunTask`, `useCancelTask` from `@/hooks/useTask`; `useStepList` from `@/hooks/useStep`; `StepList` from `@/components/step/StepList`
- Do NOT import `useTask` -- task status is derived from the existing `tasks` array via `tasks.find()`
- Read `selectedTaskId` and `setSelectedStepId` from `useUIStore` inside `ProjectTaskView`
- Pass `selectedTaskId` to `<TaskTimeline selectedTaskId={selectedTaskId}>` for highlight
- Derive selected task: `const selectedTask = tasks?.find(t => t.task_id === selectedTaskId) ?? null`
- Conditionally render `<SelectedTaskActions>` only when `selectedTask` is non-null:
  ```
  {selectedTask && (
    <SelectedTaskActions task={selectedTask} onStepSelect={setSelectedStepId} />
  )}
  ```
- Define `SelectedTaskActions` as a local component with props `{ task: Task; onStepSelect: (id: string) => void }`:
  - Inside this component (where `task.task_id` is guaranteed to be a string), call:
    - `const runTask = useRunTask()`
    - `const cancelTask = useCancelTask()`
    - `const { data: steps, isLoading } = useStepList(task.task_id)` -- safe because component only mounts when task is non-null
  - Render Run button: `onClick={() => runTask.mutate(task.task_id)}`, `disabled` when status is not `"Draft"` or `runTask.isPending`
  - Render Cancel button: `onClick={() => cancelTask.mutate(task.task_id)}`, `disabled` when status is not `"Queued" | "Running" | "Blocked"` or `cancelTask.isPending`
  - Render StepList: `<div className="max-h-64 overflow-auto"><StepList steps={steps ?? []} onSelect={onStepSelect} /></div>`
  - Show loading state while `isLoading` is true
- Mutation call syntax (bare string, NOT object): `runTask.mutate(task.task_id)` and `cancelTask.mutate(task.task_id)`

**Task 4 -- DetailPanel conditional (M)**
- File: `src/components/layout/DetailPanel.tsx`
- Add import: `useTask` from `@/hooks/useTask`; `StatusBadge` already imported
- Read `selectedTaskId` from `useUIStore` (in addition to existing `selectedStepId`)
- Refactor the `if (!selectedStepId)` block to three-way conditional:
  1. `selectedStepId` -> render existing `<StepDetailView stepId={selectedStepId} />` (no change)
  2. `!selectedStepId && selectedTaskId` -> render `<TaskDetailView taskId={selectedTaskId} />` (narrowed to `string`)
  3. Neither -> render placeholder "Select a task to view details"
- Define `TaskDetailView` as a local component with prop `{ taskId: string }`:
  - Call `useTask(taskId)` inside this component -- safe because `taskId` is typed as `string` (non-null guaranteed by the conditional mount)
  - Display: title, status (StatusBadge), objective, selected_policy, provider_binding, created_at, updated_at
  - Follow same layout pattern as `StepDetailView` (same panel width, padding, spacing)

**Task 5 -- Manual integration test (S)**
- Prerequisites: a project must be open with at least one task in Draft status. A provider does not need to be fully configured -- the test can verify UI behavior even if the backend returns an error on Run.
- Run `cargo tauri dev`
- Verify UI wiring (these verify the frontend regardless of backend state):
  - Task click shows selection highlight ring on the clicked TaskCard
  - Task click shows StepList section and Run/Cancel buttons below TaskTimeline
  - Run button is enabled for Draft tasks, disabled otherwise
  - Cancel button is enabled for Queued/Running/Blocked tasks, disabled otherwise
  - Clicking Run invokes the mutation (verify via browser DevTools Network tab or console -- even if the backend errors, the mutation should fire)
  - Step click switches DetailPanel to StepDetailView
  - Task switch clears step selection and shows new task's details
  - No-task-selected state shows "Select a task to view details" placeholder in DetailPanel
- If a test provider IS configured, additionally verify:
  - Run -> steps appear in StepList in real time
  - Cancel -> task status changes to Cancelled

**Task 6 -- Type check (S)**
- Run `npm run build` and confirm zero errors

## Verification Strategy

### Per-component Verification

| Component | Verification |
|-----------|-------------|
| uiStore | Click Task A, click Step, click Task B -- confirm `selectedStepId` resets to null (check via React DevTools or UI behavior) |
| TaskCard | Selected task has `ring-2 ring-primary` highlight. Unselected tasks do not. Switching tasks moves the highlight |
| MainPanel | Click a Draft task -- Run enabled, Cancel disabled. Click a Running task -- Run disabled, Cancel enabled. StepList renders steps or "No steps" |
| DetailPanel | No selection -> placeholder. Task selected -> TaskDetailView with correct fields. Step selected -> StepDetailView (existing) |

### Integration Test Scenarios

1. **Happy path**: Create task -> Run -> observe steps appearing in StepList -> click step -> DetailPanel shows step detail -> step completes -> status updates in real time
2. **Cancel flow**: Run task -> Cancel -> status changes to Cancelled, buttons both disabled
3. **Task switch**: Select Task A with steps -> select Step 2 -> switch to Task B -> Step selection cleared, DetailPanel shows Task B details, highlight moves to Task B
4. **Empty state**: Select task with no steps -> "No steps for this task." message shown

### Manual Verification Checkpoints

- [ ] `npm run build` passes with zero type errors
- [ ] `cargo tauri dev` launches without errors
- [ ] All 8 success criteria from design doc verified

## Rollback Plan

Each file change is independently revertable:

1. **uiStore.ts**: Revert the single-line change (remove `, selectedStepId: null` from `setSelectedTaskId`)
2. **TaskCard.tsx**: Remove `selected` prop and highlight class. **TaskTimeline.tsx**: Remove `selectedTaskId` prop
3. **MainPanel.tsx**: Remove the added imports, `selectedTaskId`/hook calls, `SelectedTaskActions` component, Run/Cancel buttons, and StepList section. Restore original `ProjectTaskView`
4. **DetailPanel.tsx**: Remove `TaskDetailView` function and `selectedTaskId` usage. Restore original `if (!selectedStepId)` guard

Since no new files are created and no backend changes are made, a full revert is simply `git checkout -- src/lib/store/uiStore.ts src/components/layout/MainPanel.tsx src/components/layout/DetailPanel.tsx src/components/task/TaskCard.tsx src/components/task/TaskTimeline.tsx`.

## Plan Review (2nd Cycle)

### Status: APPROVED

### Previous Findings Resolution

| # | Original Finding | Resolved? | Evidence |
|---|-----------------|-----------|----------|
| 1 | Critical: `useStepList` null taskId -- child component pattern needed | Yes | Plan Task 3 defines `SelectedTaskActions` as a child component that only mounts when `selectedTask` is non-null (plan lines 83-96). `useStepList(task.task_id)` is called inside this component where `task` is guaranteed to be a `Task` object. This matches the existing `StepDetailView` pattern in `DetailPanel.tsx` (line 40). |
| 2 | Critical: `useTask` null taskId in DetailPanel -- same pattern | Yes | Plan Task 4 defines `TaskDetailView` with prop `{ taskId: string }` (plan lines 108-111). It only mounts when `selectedTaskId` is narrowed to non-null via the three-way conditional (plan lines 104-107). `useTask(taskId)` always receives a valid string. |
| 3 | Major: Redundant `useTask` -- derive from `useTaskList` | Yes | Plan Task 3 explicitly states "Do NOT import `useTask`" (plan line 79) and derives the selected task via `tasks.find(t => t.task_id === selectedTaskId)` (plan line 82). Context doc also documents this decision with rationale (context doc lines 25). |
| 4 | Major: Mutation call syntax clarity | Yes | Plan Task 3 explicitly documents bare string syntax: `runTask.mutate(task.task_id)` and `cancelTask.mutate(task.task_id)` (plan line 98). Context doc confirms this against `mutations.ts` line 31 and 42 (context doc line 43-44). Verified against actual `mutations.ts` -- `mutationFn: (taskId: string)` at lines 31 and 42. |
| 5 | Minor: Task selection highlight | Yes | Plan Task 2 adds `selected?: boolean` prop to `TaskCard` with `ring-2 ring-primary` highlight (plan lines 68-73). `TaskTimeline` receives `selectedTaskId` and passes `selected={task.task_id === selectedTaskId}` to each `TaskCard` (plan lines 72-73). |
| 6 | Minor: Nested scroll | Yes | Plan Task 3 specifies `max-h-64 overflow-auto` on the StepList container (plan line 96). Risk table explicitly acknowledges nested scroll as "acceptable for MVP" (plan line 33). |
| 7 | Minor: Manual test prerequisites | Yes | Plan Task 5 now explicitly states prerequisites: "a project must be open with at least one task in Draft status" and clarifies that "A provider does not need to be fully configured" (plan line 114). Test steps are split into "UI wiring verification" (backend-independent) and optional provider-dependent verification (plan lines 116-126). |

### New Findings

| # | Severity | Vector | Area | Issue | Recommendation |
|---|----------|--------|------|-------|---------------|
| 1 | [Minor] | C | TaskCard highlight | The plan specifies `ring-2 ring-primary` for the selection highlight (plan line 69), but the existing codebase uses `ring-ring` as the ring color token (see `TaskCreateDialog.tsx` lines 59, 69, 79: `focus:ring-2 focus:ring-ring`). The `--ring` CSS variable is defined in `App.css` (lines 25, 48) and maps to blue in dark mode, which is visually appropriate. Using `ring-primary` will also work since `--primary` is defined, but it breaks the established pattern of using `ring-ring` for ring colors. | Use `ring-2 ring-ring` instead of `ring-2 ring-primary` to stay consistent with the existing focus ring pattern in the codebase. Both will produce a visible ring, so this is cosmetic consistency only. |
| 2 | [Note] | B | DetailPanel | The plan adds `useTask(taskId)` in `TaskDetailView` inside `DetailPanel.tsx` (plan line 109), which creates a new network request to fetch a single task. Meanwhile, `MainPanel` already has the full task list via `useTaskList`. The task data is already in the React Query cache (keyed as `["tasks", projectId]`), but `useTask` uses a different query key (`["tasks", "detail", taskId]` per `queries.ts` line 16), so it will NOT hit the cache -- it will make a separate API call. This is functionally correct and the plan explicitly chose this tradeoff (avoiding prop drilling from MainPanel to DetailPanel). For MVP this is acceptable since the data is small and the call is infrequent. | No change required for MVP. For a future optimization, consider using `queryClient.getQueryData` to check the task list cache before firing a detail query, or share task data via Zustand store. |
| 3 | [Note] | A | Task status types | The plan specifies Run button disabled when status is not `"Draft"` and Cancel button disabled when status is not `"Queued" | "Running" | "Blocked"` (plan lines 94-95). The `TaskStatus` type in `types/task.ts` includes `"Failed"` status, which correctly falls into "both disabled" territory. The plan's status logic is complete and handles all 7 status values correctly -- `"Done"`, `"Failed"`, and `"Cancelled"` all result in both buttons being disabled. Documenting this here for implementer clarity. | No change needed. When implementing, consider a brief inline comment listing which statuses enable each button for future maintainers. |

### Summary

The revised plan successfully addresses all 7 findings from the first review cycle. The three critical/major issues (null taskId for hooks, redundant useTask, mutation call syntax) are resolved with well-documented patterns that match existing codebase conventions.

The plan is well-scoped: 5 files modified, no new files, no backend changes, clear phase ordering with explicit dependencies. The child component pattern for null-guarding hook arguments is idiomatic React and already proven in the codebase via `StepDetailView`. The only substantive new finding is a minor inconsistency in the ring color token (`ring-primary` vs the codebase convention of `ring-ring`), which the implementer should correct during Task 2 but which does not warrant blocking the plan.
