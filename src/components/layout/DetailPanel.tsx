import { useCallback } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useTauriEvent } from "@/hooks/useTauriEvent";
import { useUIStore } from "@/lib/store/uiStore";
import { useStep, useApproveStep, useRejectStep } from "@/hooks/useStep";
import { useTask } from "@/hooks/useTask";
import { StatusBadge } from "@/components/common/StatusBadge";

interface StepStatusPayload {
  step_id: string;
  task_id: string;
  status: string;
  started_at: string | null;
  ended_at: string | null;
}

export function DetailPanel() {
  const selectedStepId = useUIStore((s) => s.selectedStepId);
  const selectedTaskId = useUIStore((s) => s.selectedTaskId);
  const queryClient = useQueryClient();

  const handleStatusChange = useCallback(() => {
    queryClient.invalidateQueries({ queryKey: ["steps"] });
    queryClient.invalidateQueries({ queryKey: ["tasks"] });
  }, [queryClient]);

  useTauriEvent<StepStatusPayload>("step:status", handleStatusChange);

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
}

function StepDetailView({ stepId }: { stepId: string }) {
  const { data: step, isLoading } = useStep(stepId);
  const approveStep = useApproveStep();
  const rejectStep = useRejectStep();

  if (isLoading) {
    return (
      <div className="w-80 border-l border-border p-4 overflow-auto bg-card">
        <p className="text-muted-foreground text-sm">Loading...</p>
      </div>
    );
  }

  if (!step) {
    return (
      <div className="w-80 border-l border-border p-4 overflow-auto bg-card">
        <p className="text-muted-foreground text-sm">Step not found</p>
      </div>
    );
  }

  return (
    <div className="w-80 border-l border-border p-4 overflow-auto bg-card space-y-4">
      <div>
        <h3 className="text-sm font-medium text-foreground">{step.step_type}</h3>
        <div className="mt-1">
          <StatusBadge status={step.status} />
        </div>
      </div>

      {step.started_at && (
        <div className="text-xs text-muted-foreground">
          Started: {step.started_at}
        </div>
      )}

      {step.ended_at && (
        <div className="text-xs text-muted-foreground">
          Ended: {step.ended_at}
        </div>
      )}

      {step.inputs && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">Inputs</h4>
          <pre className="text-xs bg-secondary p-2 rounded overflow-auto max-h-32">
            {step.inputs}
          </pre>
        </div>
      )}

      {step.outputs && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">Outputs</h4>
          <pre className="text-xs bg-secondary p-2 rounded overflow-auto max-h-32">
            {step.outputs}
          </pre>
        </div>
      )}

      {step.risk_flags && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">Risk Flags</h4>
          <p className="text-xs text-orange-400">{step.risk_flags}</p>
        </div>
      )}

      {step.status === "Blocked" && (
        <div className="space-y-2 pt-2 border-t border-border">
          <p className="text-sm text-yellow-400">Approval required</p>
          <div className="flex gap-2">
            <button
              onClick={() => approveStep.mutate({ stepId: step.step_id, comment: null })}
              disabled={approveStep.isPending}
              className="flex-1 px-3 py-1.5 bg-green-700 hover:bg-green-600 text-white text-sm rounded disabled:opacity-50"
            >
              Approve
            </button>
            <button
              onClick={() => rejectStep.mutate({ stepId: step.step_id, comment: null })}
              disabled={rejectStep.isPending}
              className="flex-1 px-3 py-1.5 bg-red-700 hover:bg-red-600 text-white text-sm rounded disabled:opacity-50"
            >
              Reject
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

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
