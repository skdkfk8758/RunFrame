import type { Step } from "@/types/step";
import { StatusBadge } from "@/components/common/StatusBadge";

interface StepDetailProps {
  step: Step;
}

export function StepDetail({ step }: StepDetailProps) {
  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-semibold">
          Step {step.order_index}: {step.step_type}
        </h3>
        <StatusBadge status={step.status} />
      </div>

      {step.provider && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">
            Provider
          </h4>
          <p className="text-sm">{step.provider}</p>
        </div>
      )}

      {step.inputs && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">
            Inputs
          </h4>
          <pre className="text-xs bg-muted p-2 rounded overflow-auto">
            {step.inputs}
          </pre>
        </div>
      )}

      {step.outputs && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">
            Outputs
          </h4>
          <pre className="text-xs bg-muted p-2 rounded overflow-auto">
            {step.outputs}
          </pre>
        </div>
      )}

      {step.logs && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">
            Logs
          </h4>
          <pre className="text-xs bg-muted p-2 rounded overflow-auto max-h-40">
            {step.logs}
          </pre>
        </div>
      )}

      {step.risk_flags && (
        <div>
          <h4 className="text-xs font-medium text-muted-foreground mb-1">
            Risk Flags
          </h4>
          <pre className="text-xs bg-destructive/10 text-destructive p-2 rounded overflow-auto">
            {step.risk_flags}
          </pre>
        </div>
      )}

      {step.started_at && (
        <div className="text-xs text-muted-foreground">
          Started: {step.started_at}
          {step.ended_at && <> | Ended: {step.ended_at}</>}
        </div>
      )}
    </div>
  );
}
