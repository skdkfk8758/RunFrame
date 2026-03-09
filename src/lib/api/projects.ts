import { invoke } from "@tauri-apps/api/core";
import type { Project } from "@/types/project";

export async function openProject(path: string): Promise<Project> {
  return invoke<Project>("open_project", { path });
}

export async function listRecentProjects(): Promise<Project[]> {
  return invoke<Project[]>("list_recent_projects");
}
