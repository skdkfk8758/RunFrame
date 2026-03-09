import { useMutation, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import * as tasksApi from "@/lib/api/tasks";
import * as stepsApi from "@/lib/api/steps";
import * as projectsApi from "@/lib/api/projects";

export function useCreateTaskMutation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (params: {
      projectId: string;
      title: string;
      objective: string | null;
      policyId: string;
    }) =>
      tasksApi.createTask(
        params.projectId,
        params.title,
        params.objective,
        params.policyId,
      ),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["tasks"] });
    },
  });
}

export function useRunTaskMutation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (taskId: string) => tasksApi.runTask(taskId),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["tasks"] });
    },
  });
}

export function useCancelTaskMutation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (taskId: string) => tasksApi.cancelTask(taskId),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["tasks"] });
    },
  });
}

export function useApproveStepMutation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (params: { stepId: string; comment: string | null }) =>
      stepsApi.approveStep(params.stepId, params.comment),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["steps"] });
      qc.invalidateQueries({ queryKey: ["tasks"] });
    },
  });
}

export function useRejectStepMutation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (params: { stepId: string; comment: string | null }) =>
      stepsApi.rejectStep(params.stepId, params.comment),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["steps"] });
      qc.invalidateQueries({ queryKey: ["tasks"] });
    },
  });
}

export function useRetryStepMutation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (stepId: string) => stepsApi.retryStep(stepId),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["steps"] });
    },
  });
}

export function useOpenProjectMutation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (path: string) => projectsApi.openProject(path),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["projects"] });
    },
  });
}

export function setupRealtimeInvalidation(queryClient: QueryClient) {
  listen("step:status", () => {
    queryClient.invalidateQueries({ queryKey: ["steps"] });
    queryClient.invalidateQueries({ queryKey: ["tasks"] });
  });
}
