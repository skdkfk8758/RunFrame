# Task UI Completion -- Context & Decisions

## Background

RunFrame is a Tauri 2 desktop application (Rust backend + React frontend) that orchestrates AI-agent task execution through a provider engine. The backend implementation is complete: tasks can be created, run, cancelled; steps execute sequentially with approval workflows.

The frontend has all the building blocks ready but disconnected:
- **Hooks**: `useRunTask()`, `useCancelTask()`, `useStepList()`, `useTask()` are defined in `src/hooks/useTask.ts` and `src/hooks/useStep.ts`
- **Components**: `StepList.tsx` is fully implemented with status badges and click handling
- **Store**: `uiStore.ts` has `selectedTaskId` and `selectedStepId` state fields
- **Mutations**: `src/lib/query/mutations.ts` has all mutation functions with proper query invalidation

The gap is purely "glue code" -- wiring these pieces into `MainPanel.tsx` and `DetailPanel.tsx`.

This work was identified after the provider engine implementation (commit `59ac944`) completed the backend side.

## Key Decisions

| Decision | Rationale | Alternatives Considered |
|----------|-----------|------------------------|
| A+B Hybrid approach (MainPanel split + DetailPanel extension) | Reuses existing 5-panel layout. Minimal new code. MainPanel already renders TaskTimeline, so adding StepList below is natural | C: Dedicated TaskView panel (6th panel too narrow), D: Modal-based (blocks terminal view), E: Sidebar drilldown (width-constrained) |
| State priority: Step > Task > placeholder | Step detail is the most actionable view (approval buttons). Task detail is informational. This ordering matches user flow: select task first, then drill into step | Task > Step (would hide approval UI when step is selected) |
| `setSelectedTaskId` clears `selectedStepId` | When switching tasks, the previous task's step selection is meaningless -- it belongs to a different task. Prevents stale step detail display | Manual clear (error-prone, requires every caller to remember) |
| Child component pattern for null-guarded hooks | `useStepList(taskId)` and `useTask(taskId)` require `string` arguments, but `selectedTaskId` is `string | null`. React hooks cannot be called conditionally. Solution: extract `SelectedTaskActions` (MainPanel) and `TaskDetailView` (DetailPanel) as child components that only mount when their respective ID is non-null. The hook inside always receives a valid string. | (a) Add `enabled: !!taskId` to query factories in queries.ts -- works but modifies a shared file for a UI-specific concern. (b) Inline `useQuery({...queryOptions, enabled: !!id})` at call sites -- verbose and bypasses the hook abstraction. Child component pattern is the most idiomatic React approach and matches the existing `StepDetailView` pattern in DetailPanel. |
| Derive task status from `useTaskList` instead of separate `useTask` in MainPanel | `ProjectTaskView` already has the full task list via `useTaskList(projectId)`. Finding the selected task via `tasks.find(t => t.task_id === selectedTaskId)` avoids a redundant API call. The list data is kept fresh by the same query invalidation that `useTask` would rely on. | Call `useTask(selectedTaskId)` for potentially fresher single-task data -- rejected because both queries share the `["tasks"]` invalidation key, so staleness is not a concern. |
| `TaskDetailView` as local function in DetailPanel.tsx | No new file creation. The view is simple (6 fields) and only used in one place. Keeps the change footprint minimal | Separate `TaskDetailView.tsx` file (overkill for ~30 lines) |
| TaskCard selection highlight via `selected` prop | Provides immediate visual feedback when a task is clicked. Without it, the only indication of selection is the StepList appearing below, which is easy to miss. Uses `ring-2 ring-primary` consistent with focus ring patterns in the codebase. | (a) Read `selectedTaskId` from uiStore directly in TaskCard -- works but couples a leaf component to global state. Prop-based approach is more testable and explicit. (b) Defer to follow-up -- rejected because it is a small change that significantly improves UX. |
| Keep `StepDetail.tsx` and `ApprovalDialog.tsx` unused | `DetailPanel` already has a richer `StepDetailView` with inline approval buttons. Replacing would be a lateral move with no user benefit | Import StepDetail.tsx instead (less rich, missing inline approval), Use ApprovalDialog.tsx (more clicks for user) |
| `useRetryStep` deferred to separate task | The retry UI requires additional UX decisions (when to show, confirmation dialog). Mixing it in would expand scope | Include retry button alongside Run/Cancel (scope creep) |

## Technical Context

### Relevant Patterns in Current Codebase

- **State management**: Zustand store (`useUIStore`) with flat state and setter functions. Selectors use `(s) => s.fieldName` pattern
- **Data fetching**: TanStack React Query with query factories in `src/lib/query/queries.ts` and mutation hooks in `src/lib/query/mutations.ts`. Cache invalidation via `queryKey` arrays (`["tasks"]`, `["steps"]`)
- **Real-time updates**: Tauri events (`step:status`) trigger query invalidation. Already set up in `DetailPanel.tsx` via `useTauriEvent` and globally in `mutations.ts` via `setupRealtimeInvalidation`
- **Component style**: Tailwind CSS utility classes. Dark theme colors (`bg-card`, `text-foreground`, `text-muted-foreground`). Consistent `w-80 border-l border-border p-4` pattern for DetailPanel
- **Mutation hooks**: Return TanStack mutation objects. Called via `.mutate(params)`. Expose `.isPending` for loading state

### API Contracts That Must Be Preserved

- `useRunTask()` returns a TanStack mutation. Call with bare string: `runTask.mutate(taskId)` -- NOT `runTask.mutate({ taskId })`. Confirmed in `mutations.ts` line 31: `mutationFn: (taskId: string) => tasksApi.runTask(taskId)`
- `useCancelTask()` same pattern: `cancelTask.mutate(taskId)` -- bare string. Confirmed in `mutations.ts` line 42: `mutationFn: (taskId: string) => tasksApi.cancelTask(taskId)`
- `useStepList(taskId: string)` -- requires non-null string. Returns `{ data: Step[], isLoading }`. Has NO `enabled` guard internally, so passing null/undefined will fire an API request with invalid ID
- `useTask(taskId: string)` -- requires non-null string. Returns `{ data: Task, isLoading }`. Same caveat as above
- `StepList` component props: `{ steps: Step[], onSelect?: (stepId: string) => void }`
- `TaskCard` props: `{ task: Task, onClick?: () => void }` -- will be extended with `selected?: boolean`
- `TaskTimeline` props: `{ tasks: Task[] }` -- will be extended with `selectedTaskId?: string | null`
- `TaskCard` already calls `setSelectedTaskId(task.task_id)` on click via `TaskTimeline`

### Performance Constraints

- StepList should use `max-h-64 overflow-auto` to prevent MainPanel from growing unbounded
- No new subscriptions or polling needed -- existing `step:status` event + query invalidation handles real-time updates

### Security Considerations

- None. This is purely UI wiring with no new IPC commands, no new Tauri permissions, and no new data exposure

## Open Questions

1. ~~**TaskCard selection highlight**~~: Resolved -- Task 2 now adds `selected` prop to TaskCard with `ring-2 ring-primary` highlight
2. **Run button confirmation**: Should clicking "Run" require confirmation? Currently, the design has no confirmation step. For MVP this is acceptable, but may need revisiting for destructive operations
3. **StepList empty state during loading**: `useStepList` may briefly show "No steps" before data loads for a newly run task. The `SelectedTaskActions` component shows a loading indicator while `isLoading` is true, which partially addresses this
