export type TaskStatus =
  | "Draft"
  | "Queued"
  | "Running"
  | "Blocked"
  | "Done"
  | "Failed"
  | "Cancelled";

export interface Task {
  task_id: string;
  project_id: string;
  title: string;
  objective: string | null;
  selected_policy: string;
  provider_binding: string | null;
  status: TaskStatus;
  created_at: string;
  updated_at: string;
}
