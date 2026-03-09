import type { Task } from "@/types/task";
import { TaskCard } from "@/components/task/TaskCard";
import { useUIStore } from "@/lib/store/uiStore";

interface TaskTimelineProps {
  tasks: Task[];
  selectedTaskId?: string | null;
}

export function TaskTimeline({ tasks, selectedTaskId }: TaskTimelineProps) {
  const setSelectedTaskId = useUIStore((s) => s.setSelectedTaskId);

  if (tasks.length === 0) {
    return (
      <p className="text-xs text-muted-foreground">
        No tasks yet. Create a task to get started.
      </p>
    );
  }

  return (
    <div className="space-y-2">
      {tasks.map((task) => (
        <TaskCard
          key={task.task_id}
          task={task}
          selected={task.task_id === selectedTaskId}
          onClick={() => setSelectedTaskId(task.task_id)}
        />
      ))}
    </div>
  );
}
