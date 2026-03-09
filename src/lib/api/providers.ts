import { invoke } from "@tauri-apps/api/core";
import type { Provider } from "@/types/provider";

export async function listProviders(): Promise<Provider[]> {
  return invoke<Provider[]>("list_providers");
}

export async function getProviderStatus(
  providerId: string,
): Promise<Provider> {
  return invoke<Provider>("get_provider_status", { providerId });
}
