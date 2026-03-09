import { useState } from "react";
import { useUIStore } from "@/lib/store/uiStore";
import { useOpenProjectWithDialog } from "@/hooks/useProject";
import { useTaskList, useCreateTask, useRunTask, useCancelTask } from "@/hooks/useTask";
import { useStepList } from "@/hooks/useStep";
import { TaskTimeline } from "@/components/task/TaskTimeline";
import { TaskCreateDialog } from "@/components/task/TaskCreateDialog";
import { StepList } from "@/components/step/StepList";
import type { Task } from "@/types/task";

export function MainPanel() {
  const currentProjectId = useUIStore((s) => s.currentProjectId);
  const [dialogOpen, setDialogOpen] = useState(false);
  const { openWithDialog } = useOpenProjectWithDialog();
  const createTask = useCreateTask();

  if (!currentProjectId) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center gap-4">
        <p className="text-muted-foreground">프로젝트를 열어주세요</p>
        <button
          onClick={openWithDialog}
          className="px-4 py-2 bg-primary text-primary-foreground rounded hover:opacity-90 text-sm"
        >
          Open Folder
        </button>
      </div>
    );
  }

  return (
    <div className="flex-1 p-4 overflow-auto">
      <ProjectTaskView
        projectId={currentProjectId}
        dialogOpen={dialogOpen}
        setDialogOpen={setDialogOpen}
        createTask={createTask}
      />
    </div>
  );
}

function ProjectTaskView({
  projectId,
  dialogOpen,
  setDialogOpen,
  createTask,
}: {
  projectId: string;
  dialogOpen: boolean;
  setDialogOpen: (open: boolean) => void;
  createTask: ReturnType<typeof useCreateTask>;
}) {
  const { data: tasks, isLoading } = useTaskList(projectId);
  const selectedTaskId = useUIStore((s) => s.selectedTaskId);
  const setSelectedStepId = useUIStore((s) => s.setSelectedStepId);
  const selectedTask = tasks?.find((t) => t.task_id === selectedTaskId) ?? null;

  const handleCreate = (data: {
    title: string;
    objective: string;
    policyId: string;
  }) => {
    createTask.mutate({
      projectId,
      title: data.title,
      objective: data.objective || null,
      policyId: data.policyId,
    });
  };

  return (
    <>
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-sm font-medium">Tasks</h2>
        <button
          onClick={() => setDialogOpen(true)}
          className="px-3 py-1.5 text-xs bg-primary text-primary-foreground rounded hover:opacity-90"
        >
          + New Task
        </button>
      </div>

      {isLoading ? (
        <p className="text-xs text-muted-foreground">Loading tasks...</p>
      ) : (
        <TaskTimeline tasks={tasks ?? []} selectedTaskId={selectedTaskId} />
      )}

      {selectedTask && (
        <SelectedTaskActions task={selectedTask} onStepSelect={setSelectedStepId} />
      )}

      <TaskCreateDialog
        open={dialogOpen}
        onClose={() => setDialogOpen(false)}
        onCreate={handleCreate}
      />
    </>
  );
}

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
          {runTask.isPending ? "Starting..." : "▶ Run"}
        </button>
        <button
          onClick={() => cancelTask.mutate(task.task_id)}
          disabled={!canCancel || cancelTask.isPending}
          className="px-3 py-1.5 text-xs bg-red-700 hover:bg-red-600 text-white rounded disabled:opacity-50"
        >
          {cancelTask.isPending ? "Cancelling..." : "■ Cancel"}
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
