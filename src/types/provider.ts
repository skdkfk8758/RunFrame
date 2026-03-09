export type ProviderStatus = "Available" | "Unavailable" | "Error";

export interface Provider {
  provider_id: string;
  name: string;
  cli_command: string;
  supports_plan: boolean;
  supports_patch: boolean;
  supports_review: boolean;
  supports_long_run: boolean;
  status: ProviderStatus;
}
