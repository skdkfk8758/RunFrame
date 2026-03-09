# Task UI Completion -- Detailed Task Breakdown

> Generated from `2026-03-09-task-ui-completion-plan.md`
> Total estimate: ~15 minutes (5 tasks, 2 batches)

---

## Batch 1: Foundation (Tasks 1-2)

These tasks have no dependencies on each other and can be done in parallel.
**Verification checkpoint**: `npm run build` after both are complete.

---

### Task 1: uiStore -- Clear selectedStepId on task switch

- **Estimate**: 2 min | **Complexity**: Low | **Risk**: Low
- **File**: `/Users/carpdm/Workspace/RunFrame/src/lib/store/uiStore.ts`

#### Change

Line 28, change:
```ts
setSelectedTaskId: (id) => set({ selectedTaskId: id }),
```
to:
```ts
setSelectedTaskId: (id) => set({ selectedTaskId: id, selectedStepId: null }),
```

#### TDD Steps

1. **Test (mental)**: Currently, clicking Task A -> Step 1 -> Task B leaves `selectedStepId` pointing at Task A's step. After this fix, switching tasks must reset `selectedStepId` to null.
2. **Implement**: Single-line change as shown above.
3. **Verify**: `npm run build` -- must pass with zero type errors.

---

### Task 2: TaskCard selection highlight + TaskTimeline prop threading

- **Estimate**: 3 min | **Complexity**: Low | **Risk**: Low
- **Files**:
  - `/Users/carpdm/Workspace/RunFrame/src/components/task/TaskCard.tsx`
  - `/Users/carpdm/Workspace/RunFrame/src/components/task/TaskTimeline.tsx`

#### Changes -- TaskCard.tsx

1. Add `selected?: boolean` to `TaskCardProps` interface (line 4-7):

```ts
interface TaskCardProps {
  task: Task;
  onClick?: () => void;
  selected?: boolean;
}
```

2. Update the component destructuring (line 9):

```ts
export function TaskCard({ task, onClick, selected }: TaskCardProps) {
```

3. Apply conditional highlight class on the outer div (line 12). Use `ring-ring` (not `ring-primary`) to match existing codebase focus ring pattern:

```ts
<div
  className={`p-3 border border-border rounded cursor-pointer hover:bg-accent ${selected ? "ring-2 ring-ring" : ""}`}
  onClick={onClick}
>
```

#### Changes -- TaskTimeline.tsx

1. Add `selectedTaskId` to `TaskTimelineProps` (line 5-7):

```ts
interface TaskTimelineProps {
  tasks: Task[];
  selectedTaskId?: string | null;
}
```

2. Update component destructuring (line 9):

```ts
export function TaskTimeline({ tasks, selectedTaskId }: TaskTimelineProps) {
```

3. Pass `selected` prop to each `TaskCard` (line 23-27):

```tsx
<TaskCard
  key={task.task_id}
  task={task}
  selected={task.task_id === selectedTaskId}
  onClick={() => setSelectedTaskId(task.task_id)}
/>
```

#### TDD Steps

1. **Test (type check)**: After changes, `TaskCard` must accept optional `selected` boolean. `TaskTimeline` must accept optional `selectedTaskId`. Existing call sites without these props must still compile.
2. **Implement**: Apply the 3 changes to each file as listed above.
3. **Verify**: `npm run build` -- must pass with zero type errors.

---

### Batch 1 Verification Checkpoint

```bash
npm run build
```

Expected: zero type errors. All existing functionality preserved (new props are optional).

---

## Batch 2: UI Wiring (Tasks 3-4)

These depend on Task 1 (uiStore reset). Task 3 (MainPanel) should be done before Task 4 (DetailPanel) for easier end-to-end testing, but they are technically independent.
**Verification checkpoint**: `npm run build` after both are complete.

---

### Task 3: MainPanel -- Wire Run/Cancel buttons and StepList

- **Estimate**: 5 min | **Complexity**: Medium | **Risk**: Medium
- **File**: `/Users/carpdm/Workspace/RunFrame/src/components/layout/MainPanel.tsx`

#### Changes

**1. Add imports** (after existing imports, line 6):

```ts
import { useRunTask, useCancelTask } from "@/hooks/useTask";
import { useStepList } from "@/hooks/useStep";
import { StepList } from "@/components/step/StepList";
import type { Task } from "@/types/task";
```

Do NOT import `useTask` -- derive task from existing `useTaskList` data.

**2. Read store values inside `ProjectTaskView`** (after line 51, inside the component):

```ts
const selectedTaskId = useUIStore((s) => s.selectedTaskId);
const setSelectedStepId = useUIStore((s) => s.setSelectedStepId);
const selectedTask = tasks?.find((t) => t.task_id === selectedTaskId) ?? null;
```

**3. Pass `selectedTaskId` to `TaskTimeline`** (replace line 81):

```tsx
<TaskTimeline tasks={tasks ?? []} selectedTaskId={selectedTaskId} />
```

**4. Add `SelectedTaskActions` render block** after `TaskTimeline` and before closing `)}` of the loading ternary (after line 82, still inside the else branch):

```tsx
{selectedTask && (
  <SelectedTaskActions task={selectedTask} onStepSelect={setSelectedStepId} />
)}
```

**5. Define `SelectedTaskActions` component** at the bottom of the file (after `ProjectTaskView`):

```tsx
function SelectedTaskActions({
  task,
  onStepSelect,
}: {
  task: Task;
  onStepSelect: (id: string) => void;
}) {
  const runTask = useRunTask();
  const cancelTask = useCancelTask();
  const { data: steps, isLoading } = useStepList(task.task_id);

  const canRun = task.status === "Draft";
  const canCancel =
    task.status === "Queued" ||
    task.status === "Running" ||
    task.status === "Blocked";

  return (
    <div className="mt-4 space-y-3">
      <div className="flex gap-2">
        <button
          onClick={() => runTask.mutate(task.task_id)}
          disabled={!canRun || runTask.isPending}
          className="px-3 py-1.5 text-xs bg-green-700 hover:bg-green-600 text-white rounded disabled:opacity-50"
        >
          {runTask.isPending ? "Starting..." : "Run"}
        </button>
        <button
          onClick={() => cancelTask.mutate(task.task_id)}
          disabled={!canCancel || cancelTask.isPending}
          className="px-3 py-1.5 text-xs bg-red-700 hover:bg-red-600 text-white rounded disabled:opacity-50"
        >
          {cancelTask.isPending ? "Cancelling..." : "Cancel"}
        </button>
      </div>

      <div>
        <h3 className="text-xs font-medium text-muted-foreground mb-2">Steps</h3>
        {isLoading ? (
          <p className="text-xs text-muted-foreground">Loading steps...</p>
        ) : (
          <div className="max-h-64 overflow-auto">
            <StepList steps={steps ?? []} onSelect={onStepSelect} />
          </div>
        )}
      </div>
    </div>
  );
}
```

#### Key Constraints

- Mutation calls are **bare string**: `runTask.mutate(task.task_id)` -- NOT `runTask.mutate({ taskId: ... })`
- `useStepList(task.task_id)` is safe because `SelectedTaskActions` only mounts when `selectedTask` is non-null (child component pattern)
- `useUIStore` import already exists at line 2

#### TDD Steps

1. **Test (type check)**: The `SelectedTaskActions` component must accept `{ task: Task; onStepSelect: (id: string) => void }`. `runTask.mutate()` and `cancelTask.mutate()` must accept `string`. `useStepList()` must receive `string`.
2. **Implement**: Apply all 5 changes as listed above.
3. **Verify**: `npm run build` -- must pass with zero type errors.

---

### Task 4: DetailPanel -- Add TaskDetailView with three-way conditional

- **Estimate**: 5 min | **Complexity**: Medium | **Risk**: Low
- **File**: `/Users/carpdm/Workspace/RunFrame/src/components/layout/DetailPanel.tsx`

#### Changes

**1. Add import** (after existing imports, line 5):

```ts
import { useTask } from "@/hooks/useTask";
```

**2. Read `selectedTaskId` from store** (line 17, add after `selectedStepId`):

```ts
const selectedTaskId = useUIStore((s) => s.selectedTaskId);
```

**3. Replace the conditional rendering block** (lines 27-37). Replace:

```tsx
if (!selectedStepId) {
  return (
    <div className="w-80 border-l border-border p-4 overflow-auto bg-card">
      <p className="text-muted-foreground text-sm">
        Select a step to view details
      </p>
    </div>
  );
}

return <StepDetailView stepId={selectedStepId} />;
```

with the three-way conditional (priority: Step > Task > placeholder):

```tsx
if (selectedStepId) {
  return <StepDetailView stepId={selectedStepId} />;
}

if (selectedTaskId) {
  return <TaskDetailView taskId={selectedTaskId} />;
}

return (
  <div className="w-80 border-l border-border p-4 overflow-auto bg-card">
    <p className="text-muted-foreground text-sm">
      Select a task to view details
    </p>
  </div>
);
```

Note: placeholder text changes from "Select a step" to "Select a task" since tasks are now the entry point.

**4. Define `TaskDetailView` component** after `StepDetailView` (at the end of the file):

```tsx
function TaskDetailView({ taskId }: { taskId: string }) {
  const { data: task, isLoading } = useTask(taskId);

  if (isLoading) {
    return (
      <div className="w-80 border-l border-border p-4 overflow-auto bg-card">
        <p className="text-muted-foreground text-sm">Loading...</p>
      </div>
    );
  }

  if (!task) {
    return (
      <div className="w-80 border-l border-border p-4 overflow-auto bg-card">
        <p className="text-muted-foreground text-sm">Task not found</p>
      </div>
    );
  }

  return (
    <div className="w-80 border-l border-border p-4 overflow-auto bg-card space-y-4">
      <div>
        <h3 className="text-sm font-medium text-foreground">{task.title}</h3>
        <div className="mt-1">
          <StatusBadge status={task.status} />
        </div>
      </div>

      {task.objective && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">Objective</h4>
          <p className="text-xs text-foreground">{task.objective}</p>
        </div>
      )}

      <div>
        <h4 className="text-xs font-medium text-muted-foreground mb-1">Policy</h4>
        <p className="text-xs text-foreground">{task.selected_policy}</p>
      </div>

      {task.provider_binding && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">Provider</h4>
          <p className="text-xs text-foreground">{task.provider_binding}</p>
        </div>
      )}

      <div className="text-xs text-muted-foreground space-y-1">
        <div>Created: {task.created_at}</div>
        <div>Updated: {task.updated_at}</div>
      </div>
    </div>
  );
}
```

#### Key Constraints

- `TaskDetailView` only mounts when `selectedTaskId` is narrowed to `string` (non-null), so `useTask(taskId)` always receives a valid string
- Layout pattern mirrors `StepDetailView`: same `w-80 border-l border-border p-4 overflow-auto bg-card space-y-4`
- `StatusBadge` import already exists at line 6

#### TDD Steps

1. **Test (type check)**: `TaskDetailView` must accept `{ taskId: string }`. `useTask()` must receive `string`. Three-way conditional must be exhaustive (all branches return JSX).
2. **Implement**: Apply all 4 changes as listed above.
3. **Verify**: `npm run build` -- must pass with zero type errors.

---

### Batch 2 Verification Checkpoint

```bash
npm run build
```

Expected: zero type errors. Full UI flow is wired.

---

## Task 5: Final Verification

- **Estimate**: 3 min | **Complexity**: Low | **Risk**: None
- **Files**: None (verification only)

#### Steps

1. Run `npm run build` -- confirm zero type errors.
2. (Optional) Run `cargo tauri dev` and verify:
   - Clicking a task shows highlight ring on TaskCard
   - Run/Cancel buttons and StepList appear below TaskTimeline
   - Run button enabled only for `Draft` tasks
   - Cancel button enabled only for `Queued`/`Running`/`Blocked` tasks
   - Clicking a step switches DetailPanel to StepDetailView
   - Clicking a different task clears step selection
   - No task selected shows "Select a task to view details" placeholder
   - Task selected (no step) shows TaskDetailView with title, status, objective, policy, provider, timestamps

#### Verification Command

```bash
npm run build
```

---

## Summary

| Task | Batch | File(s) | Lines Changed | Estimate |
|------|-------|---------|---------------|----------|
| 1. uiStore reset | 1 | `uiStore.ts` | ~1 | 2 min |
| 2. TaskCard/Timeline highlight | 1 | `TaskCard.tsx`, `TaskTimeline.tsx` | ~8 | 3 min |
| 3. MainPanel wiring | 2 | `MainPanel.tsx` | ~55 | 5 min |
| 4. DetailPanel conditional | 2 | `DetailPanel.tsx` | ~55 | 5 min |
| 5. Final verification | -- | none | 0 | 3 min |

**Reminders for implementer**:
- Use `ring-ring` (not `ring-primary`) for selection highlight -- matches existing codebase pattern
- Mutation calls are bare string: `runTask.mutate(task.task_id)` -- not wrapped in an object
- Child component pattern prevents null hook arguments -- do not add `enabled` guards to shared query factories
- `useTask` is only imported in `DetailPanel.tsx` -- `MainPanel.tsx` uses `tasks.find()` from `useTaskList` instead
