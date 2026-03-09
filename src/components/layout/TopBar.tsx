import { StatusBadge } from "@/components/common/StatusBadge";

export function TopBar() {
  return (
    <header className="h-12 border-b border-border flex items-center px-4 gap-4 bg-background">
      <h1 className="text-lg font-semibold">RunFrame</h1>
      <span className="text-xs text-muted-foreground">myproject</span>
      <span className="text-xs text-muted-foreground">main</span>
      <span className="text-xs text-muted-foreground">No active task</span>
      <div className="ml-auto flex items-center gap-2">
        <span className="text-xs text-muted-foreground">Policy: default</span>
        <StatusBadge status="Available" />
      </div>
    </header>
  );
}
