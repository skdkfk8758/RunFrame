import type { Task } from "@/types/task";
import { StatusBadge } from "@/components/common/StatusBadge";

interface TaskCardProps {
  task: Task;
  onClick?: () => void;
}

export function TaskCard({ task, onClick }: TaskCardProps) {
  return (
    <div
      className="p-3 border border-border rounded cursor-pointer hover:bg-accent"
      onClick={onClick}
    >
      <div className="flex justify-between items-center">
        <span className="font-medium text-sm">{task.title}</span>
        <StatusBadge status={task.status} />
      </div>
      <div className="mt-1 text-xs text-muted-foreground">
        {task.selected_policy}
      </div>
    </div>
  );
}
