# Code Review Report

## Steel-Man

This implementation takes the most conservative possible approach: it wires existing, already-tested hooks and components into the UI via pure prop-threading and local child components, with zero new files and zero backend changes. The child component pattern (mounting `SelectedTaskActions` and `TaskDetailView` only when their respective IDs are non-null) eliminates an entire class of null-safety bugs without adding runtime guards to shared query factories. This design is optimal when the goal is to connect a fully-built backend to the UI with minimal risk and maximum reversibility.

## Verdict: PASS

## Executive Summary

The implementation matches the design spec with high fidelity across all 5 target files. All planned changes are present, the build passes with zero type errors, and the code follows established codebase patterns (child component null-guarding, Zustand selector pattern, Tailwind utility classes). The plan's advisory note about using `ring-ring` instead of `ring-primary` was correctly applied. No blocking issues found.

## Blocking Issues (must fix before completion)

| # | File | Issue | Fix Required |
|---|------|-------|-------------|
| (none) | | | |

## Advisory Notes (non-blocking improvements)

| # | File | Suggestion |
|---|------|-----------|
| 1 | `src/components/layout/DetailPanel.tsx` | `TaskDetailView` calls `useTask(taskId)` which uses a separate query key (`["tasks", "detail", taskId]`) from the already-cached task list (`["tasks", projectId]`). This results in a redundant network request. For MVP this is acceptable (as the plan explicitly acknowledged), but a future optimization could use `queryClient.getQueryData` or share via store. |
| 2 | `src/components/layout/DetailPanel.tsx` | The panel wrapper `div` with `w-80 border-l border-border p-4 overflow-auto bg-card` is repeated 4 times across `TaskDetailView` (3 branches) and the placeholder. Consider extracting a `DetailPanelShell` wrapper to reduce duplication. The same pattern exists in the pre-existing `StepDetailView`, so this is a pre-existing concern amplified by the new code. |
| 3 | `src/components/layout/MainPanel.tsx` | The Run/Cancel buttons use raw `<button>` elements with inline Tailwind classes (`bg-green-700`, `bg-red-700`). The rest of the codebase uses similar raw elements (e.g., `TaskCreateDialog`), so this is consistent for now, but as the UI grows, extracting a shared `Button` component would reduce style drift. |

## Architecture Assessment

The implementation matches the planned architecture exactly:

- **MainPanel**: Correctly extended with `SelectedTaskActions` child component containing Run/Cancel buttons and `StepList`. Uses `tasks.find()` from existing `useTaskList` data (not a separate `useTask` call) as specified. The child component pattern ensures `useStepList(task.task_id)` always receives a valid string.
- **DetailPanel**: Three-way conditional correctly implements the Step > Task > placeholder priority rule. `TaskDetailView` is a local function component as specified. Displays all required fields: title, status (via `StatusBadge`), objective, policy, provider binding, timestamps.
- **uiStore**: Single-line change adds `selectedStepId: null` to `setSelectedTaskId`, ensuring task switches clear stale step selections.
- **TaskCard/TaskTimeline**: `selected` prop added with `ring-2 ring-ring` highlight (correctly using `ring-ring` per the plan review's advisory, not `ring-primary`). `selectedTaskId` prop threaded through `TaskTimeline` to `TaskCard`.
- **Module boundaries**: No circular dependencies introduced. All imports follow the existing `@/` alias convention with correct dependency direction (layout components -> task/step components -> hooks -> store).

## Verification Drift Assessment

| Changed File | Corresponding Test | Status |
|-------------|-------------------|--------|
| `src/lib/store/uiStore.ts` | No test file exists | No tests in project (pre-existing gap) |
| `src/components/task/TaskCard.tsx` | No test file exists | No tests in project (pre-existing gap) |
| `src/components/task/TaskTimeline.tsx` | No test file exists | No tests in project (pre-existing gap) |
| `src/components/layout/MainPanel.tsx` | No test file exists | No tests in project (pre-existing gap) |
| `src/components/layout/DetailPanel.tsx` | No test file exists | No tests in project (pre-existing gap) |

Note: The entire frontend has zero test files (`*.test.*`, `*.spec.*`). This is a pre-existing gap, not introduced by this change. The build (`tsc && vite build`) serves as the only automated verification, and it passes cleanly.

## Positive Observations

- **Exact spec compliance**: The implementation matches the task breakdown document almost line-for-line, including import ordering, prop types, component structure, and class names.
- **Correct ring token**: The plan review identified `ring-ring` as the correct token over `ring-primary`, and the implementation correctly applied this recommendation.
- **Child component null-safety pattern**: `SelectedTaskActions` and `TaskDetailView` are only mounted when their respective IDs are non-null, eliminating the need for `enabled` guards on hooks -- matching the existing `StepDetailView` pattern.
- **Mutation call syntax**: `runTask.mutate(task.task_id)` correctly uses bare string arguments matching the `mutationFn: (taskId: string)` signatures in `mutations.ts`.
- **Button state logic**: The `canRun` / `canCancel` logic correctly maps all 7 task statuses to appropriate button states as specified in the design doc's activation rules table.
- **Clean build**: `npm run build` passes with zero type errors and zero warnings.
