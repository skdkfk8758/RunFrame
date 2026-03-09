import { StatusBadge } from "@/components/common/StatusBadge";
import { useUIStore } from "@/lib/store/uiStore";
import { useRecentProjects, useOpenProjectWithDialog } from "@/hooks/useProject";

export function TopBar() {
  const currentProjectId = useUIStore((s) => s.currentProjectId);
  const { data: projects } = useRecentProjects();
  const { openWithDialog } = useOpenProjectWithDialog();

  const currentProject = projects?.find(
    (p) => p.project_id === currentProjectId,
  );

  return (
    <header className="h-12 border-b border-border flex items-center px-4 gap-4 bg-background">
      <h1 className="text-lg font-semibold">RunFrame</h1>
      <span className="text-xs text-muted-foreground">
        {currentProject?.name ?? "No Project"}
      </span>
      <button
        onClick={openWithDialog}
        className="text-xs px-2 py-1 rounded bg-secondary hover:bg-accent text-secondary-foreground"
      >
        Open Folder
      </button>
      <div className="ml-auto flex items-center gap-2">
        <StatusBadge status="Available" />
      </div>
    </header>
  );
}
