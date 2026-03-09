import { useQuery } from "@tanstack/react-query";
import { projectQueries } from "@/lib/query/queries";
import { useOpenProjectMutation } from "@/lib/query/mutations";

export function useRecentProjects() {
  return useQuery(projectQueries.recent());
}

export function useOpenProject() {
  return useOpenProjectMutation();
}
