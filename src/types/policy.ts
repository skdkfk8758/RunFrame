export interface Policy {
  policy_id: string;
  name: string;
  description: string | null;
  steps_template: string;
  default_provider: string | null;
  risk_rules: string | null;
}
