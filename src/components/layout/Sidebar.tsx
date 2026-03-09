import { cn } from "@/lib/utils";
import { useUIStore } from "@/lib/store/uiStore";
import { useRecentProjects, useOpenProject } from "@/hooks/useProject";

export function Sidebar() {
  const sidebarOpen = useUIStore((s) => s.sidebarOpen);
  const currentProjectId = useUIStore((s) => s.currentProjectId);
  const setCurrentProjectId = useUIStore((s) => s.setCurrentProjectId);
  const { data: projects, isLoading } = useRecentProjects();
  const openProject = useOpenProject();

  if (!sidebarOpen) return null;

  const handleProjectClick = (project: { project_id: string; path: string }) => {
    openProject.mutate(project.path, {
      onSuccess: (p) => setCurrentProjectId(p.project_id),
    });
  };

  return (
    <aside className="w-56 border-r border-border h-full bg-background flex flex-col">
      <div className="p-3 border-b border-border">
        <h3 className="text-xs font-medium text-muted-foreground uppercase tracking-wider">
          Recent Projects
        </h3>
      </div>
      <nav className="flex-1 p-2 space-y-1 overflow-auto">
        {isLoading && (
          <p className="text-xs text-muted-foreground px-3 py-2">Loading...</p>
        )}
        {projects?.length === 0 && (
          <p className="text-xs text-muted-foreground px-3 py-2">
            No projects yet
          </p>
        )}
        {projects?.map((project) => (
          <button
            key={project.project_id}
            onClick={() => handleProjectClick(project)}
            className={cn(
              "w-full text-left px-3 py-2 rounded text-sm truncate",
              "hover:bg-accent hover:text-accent-foreground",
              currentProjectId === project.project_id
                ? "bg-accent text-accent-foreground"
                : "text-muted-foreground",
            )}
            title={project.path}
          >
            {project.name}
          </button>
        ))}
      </nav>
    </aside>
  );
}
