import { useState, useEffect } from "react";
import { useQuery } from "@tanstack/react-query";
import { policyQueries } from "@/lib/query/queries";

interface TaskCreateDialogProps {
  open: boolean;
  onClose: () => void;
  onCreate?: (data: {
    title: string;
    objective: string;
    policyId: string;
  }) => void;
  isPending?: boolean;
}

export function TaskCreateDialog({
  open,
  onClose,
  onCreate,
  isPending,
}: TaskCreateDialogProps) {
  const [title, setTitle] = useState("");
  const [objective, setObjective] = useState("");
  const [policyId, setPolicyId] = useState("");
  const { data: policies, isLoading: policiesLoading } = useQuery({
    ...policyQueries.list(),
    enabled: open,
  });

  useEffect(() => {
    if (policies?.length && !policyId) {
      setPolicyId(policies[0].policy_id);
    }
  }, [policies, policyId]);

  if (!open) return null;

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!title.trim() || !policyId) return;
    onCreate?.({ title, objective, policyId });
    setTitle("");
    setObjective("");
    setPolicyId("");
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
      <div className="bg-popover border border-border rounded-lg p-6 w-96 shadow-2xl">
        <h3 className="text-lg font-semibold text-popover-foreground mb-4">Create New Task</h3>
        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-foreground mb-1">Title</label>
            <input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              className="w-full px-3 py-2 border border-border rounded bg-input text-foreground text-sm focus:outline-none focus:ring-2 focus:ring-ring"
              placeholder="Task title"
              required
            />
          </div>
          <div>
            <label className="block text-sm font-medium text-foreground mb-1">Objective</label>
            <textarea
              value={objective}
              onChange={(e) => setObjective(e.target.value)}
              className="w-full px-3 py-2 border border-border rounded bg-input text-foreground text-sm focus:outline-none focus:ring-2 focus:ring-ring"
              placeholder="What should this task accomplish?"
              rows={3}
            />
          </div>
          <div>
            <label className="block text-sm font-medium text-foreground mb-1">Policy</label>
            <select
              value={policyId}
              onChange={(e) => setPolicyId(e.target.value)}
              className="w-full px-3 py-2 border border-border rounded bg-input text-foreground text-sm focus:outline-none focus:ring-2 focus:ring-ring"
              disabled={policiesLoading}
            >
              {policiesLoading ? (
                <option disabled>Loading...</option>
              ) : policies?.length === 0 ? (
                <option disabled>No policies available</option>
              ) : (
                policies?.map((p) => (
                  <option key={p.policy_id} value={p.policy_id}>
                    {p.name}
                  </option>
                ))
              )}
            </select>
          </div>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 text-sm text-foreground border border-border rounded hover:bg-accent"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={isPending || !title.trim() || !policyId}
              className="px-4 py-2 text-sm bg-primary text-primary-foreground rounded hover:opacity-90 disabled:opacity-50"
            >
              {isPending ? "Creating..." : "Create"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
