import type { Task } from "@/types/task";
import { StatusBadge } from "@/components/common/StatusBadge";

interface TaskCardProps {
  task: Task;
  onClick?: () => void;
  selected?: boolean;
}

export function TaskCard({ task, onClick, selected }: TaskCardProps) {
  return (
    <div
      className={`p-3 border border-border rounded cursor-pointer hover:bg-accent ${selected ? "ring-2 ring-ring" : ""}`}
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
