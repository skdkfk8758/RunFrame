export type StepType =
  | "Inspect"
  | "Plan"
  | "Approval"
  | "Implement"
  | "Test"
  | "Review"
  | "Notes";

export type StepStatus =
  | "Pending"
  | "Running"
  | "Blocked"
  | "Done"
  | "Failed"
  | "Cancelled";

export interface Step {
  step_id: string;
  task_id: string;
  step_type: StepType;
  provider: string | null;
  status: StepStatus;
  order_index: number;
  started_at: string | null;
  ended_at: string | null;
  inputs: string | null;
  outputs: string | null;
  logs: string | null;
  risk_flags: string | null;
}
