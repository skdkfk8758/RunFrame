import type { Step } from "@/types/step";
import { StatusBadge } from "@/components/common/StatusBadge";

interface StepListProps {
  steps: Step[];
  onSelect?: (stepId: string) => void;
}

export function StepList({ steps, onSelect }: StepListProps) {
  if (steps.length === 0) {
    return (
      <p className="text-xs text-muted-foreground">No steps for this task.</p>
    );
  }

  return (
    <div className="space-y-2">
      {steps.map((step) => (
        <div
          key={step.step_id}
          className="p-2 border border-border rounded cursor-pointer hover:bg-accent text-sm flex items-center justify-between"
          onClick={() => onSelect?.(step.step_id)}
        >
          <span>
            {step.order_index}. {step.step_type}
          </span>
          <StatusBadge status={step.status} />
        </div>
      ))}
    </div>
  );
}
