import { cn } from "@/lib/utils";
import { useUIStore } from "@/lib/store/uiStore";

const menuItems = [
  { id: "projects", label: "Projects" },
  { id: "tasks", label: "Tasks" },
  { id: "policies", label: "Policies" },
  { id: "history", label: "History" },
] as const;

export function Sidebar() {
  const sidebarOpen = useUIStore((s) => s.sidebarOpen);

  if (!sidebarOpen) return null;

  return (
    <aside className="w-56 border-r border-border h-full bg-background flex flex-col">
      <nav className="flex-1 p-2 space-y-1">
        {menuItems.map((item) => (
          <button
            key={item.id}
            className={cn(
              "w-full text-left px-3 py-2 rounded text-sm",
              "hover:bg-accent hover:text-accent-foreground",
              "text-muted-foreground",
            )}
          >
            {item.label}
          </button>
        ))}
      </nav>
    </aside>
  );
}
