import { invoke } from "@tauri-apps/api/core";
import type { Step } from "@/types/step";
import type { ApprovalRecord } from "@/types/approval";

export async function listSteps(taskId: string): Promise<Step[]> {
  return invoke<Step[]>("list_steps", { taskId });
}

export async function getStep(stepId: string): Promise<Step> {
  return invoke<Step>("get_step", { stepId });
}

export async function approveStep(
  stepId: string,
  comment: string | null,
): Promise<ApprovalRecord> {
  return invoke<ApprovalRecord>("approve_step", { stepId, comment });
}

export async function rejectStep(
  stepId: string,
  comment: string | null,
): Promise<ApprovalRecord> {
  return invoke<ApprovalRecord>("reject_step", { stepId, comment });
}

export async function retryStep(stepId: string): Promise<Step> {
  return invoke<Step>("retry_step", { stepId });
}
