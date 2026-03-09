import { invoke } from "@tauri-apps/api/core";
import type { Policy } from "@/types/policy";

export async function listPolicies(): Promise<Policy[]> {
  return invoke<Policy[]>("list_policies");
}

export async function getPolicy(policyId: string): Promise<Policy> {
  return invoke<Policy>("get_policy", { policyId });
}
