import { useQuery } from "@tanstack/react-query";
import { stepQueries } from "@/lib/query/queries";
import {
  useApproveStepMutation,
  useRejectStepMutation,
  useRetryStepMutation,
} from "@/lib/query/mutations";

export function useStepList(taskId: string) {
  return useQuery(stepQueries.list(taskId));
}

export function useStep(stepId: string) {
  return useQuery(stepQueries.detail(stepId));
}

export function useApproveStep() {
  return useApproveStepMutation();
}

export function useRejectStep() {
  return useRejectStepMutation();
}

export function useRetryStep() {
  return useRetryStepMutation();
}
