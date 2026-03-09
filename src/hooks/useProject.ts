import { useQuery } from "@tanstack/react-query";
import { open } from "@tauri-apps/plugin-dialog";
import { projectQueries } from "@/lib/query/queries";
import { useOpenProjectMutation } from "@/lib/query/mutations";
import { useUIStore } from "@/lib/store/uiStore";

export function useRecentProjects() {
  return useQuery(projectQueries.recent());
}

export function useOpenProject() {
  return useOpenProjectMutation();
}

export function useOpenProjectWithDialog() {
  const openProject = useOpenProjectMutation();
  const setCurrentProjectId = useUIStore((s) => s.setCurrentProjectId);

  const openWithDialog = async () => {
    const selectedDir = await open({
      directory: true,
      title: "프로젝트 폴더 선택",
    });

    if (!selectedDir) return;

    openProject.mutate(selectedDir, {
      onSuccess: (project) => {
        setCurrentProjectId(project.project_id);
      },
    });
  };

  return { openWithDialog, isPending: openProject.isPending };
}
