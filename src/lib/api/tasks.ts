import { invoke } from "@tauri-apps/api/core";
import type { Task } from "@/types/task";

export async function createTask(
  projectId: string,
  title: string,
  objective: string | null,
  policyId: string,
): Promise<Task> {
  return invoke<Task>("create_task", { projectId, title, objective, policyId });
}

export async function listTasks(projectId: string): Promise<Task[]> {
  return invoke<Task[]>("list_tasks", { projectId });
}

export async function getTask(taskId: string): Promise<Task> {
  return invoke<Task>("get_task", { taskId });
}

export async function runTask(taskId: string): Promise<Task> {
  return invoke<Task>("run_task", { taskId });
}

export async function cancelTask(taskId: string): Promise<Task> {
  return invoke<Task>("cancel_task", { taskId });
}
