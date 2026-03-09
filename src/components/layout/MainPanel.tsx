import { useState } from "react";
import { useUIStore } from "@/lib/store/uiStore";
import { useOpenProjectWithDialog } from "@/hooks/useProject";
import { useTaskList, useCreateTask } from "@/hooks/useTask";
import { TaskTimeline } from "@/components/task/TaskTimeline";
import { TaskCreateDialog } from "@/components/task/TaskCreateDialog";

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
        <TaskTimeline tasks={tasks ?? []} />
      )}

      <TaskCreateDialog
        open={dialogOpen}
        onClose={() => setDialogOpen(false)}
        onCreate={handleCreate}
      />
    </>
  );
}
