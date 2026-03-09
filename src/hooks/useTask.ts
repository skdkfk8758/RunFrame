import { useQuery } from "@tanstack/react-query";
import { taskQueries } from "@/lib/query/queries";
import {
  useCreateTaskMutation,
  useRunTaskMutation,
  useCancelTaskMutation,
} from "@/lib/query/mutations";

export function useTaskList(projectId: string) {
  return useQuery(taskQueries.list(projectId));
}

export function useTask(taskId: string) {
  return useQuery(taskQueries.detail(taskId));
}

export function useCreateTask() {
  return useCreateTaskMutation();
}

export function useRunTask() {
  return useRunTaskMutation();
}

export function useCancelTask() {
  return useCancelTaskMutation();
}
