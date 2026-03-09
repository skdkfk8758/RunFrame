export type ApprovalTrigger =
  | "PlanComplete"
  | "RiskFile"
  | "TestFailure"
  | "Deletion";

export type ApprovalAction = "Approve" | "Reject" | "Retry";

export interface ApprovalRecord {
  approval_id: string;
  step_id: string;
  trigger: ApprovalTrigger;
  action: ApprovalAction;
  comment: string | null;
  created_at: string;
}
