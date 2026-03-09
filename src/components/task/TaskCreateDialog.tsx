import { useState } from "react";

interface TaskCreateDialogProps {
  open: boolean;
  onClose: () => void;
  onCreate?: (data: {
    title: string;
    objective: string;
    policyId: string;
  }) => void;
}

export function TaskCreateDialog({
  open,
  onClose,
  onCreate,
}: TaskCreateDialogProps) {
  const [title, setTitle] = useState("");
  const [objective, setObjective] = useState("");
  const [policyId, setPolicyId] = useState("default");

  if (!open) return null;

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onCreate?.({ title, objective, policyId });
    setTitle("");
    setObjective("");
    setPolicyId("default");
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
      <div className="bg-background border border-border rounded-lg p-6 w-96 shadow-lg">
        <h3 className="text-lg font-semibold mb-4">Create New Task</h3>
        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label className="block text-sm font-medium mb-1">Title</label>
            <input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              className="w-full px-3 py-2 border border-input rounded bg-background text-sm"
              placeholder="Task title"
            />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">Objective</label>
            <textarea
              value={objective}
              onChange={(e) => setObjective(e.target.value)}
              className="w-full px-3 py-2 border border-input rounded bg-background text-sm"
              placeholder="What should this task accomplish?"
              rows={3}
            />
          </div>
          <div>
            <label className="block text-sm font-medium mb-1">Policy</label>
            <select
              value={policyId}
              onChange={(e) => setPolicyId(e.target.value)}
              className="w-full px-3 py-2 border border-input rounded bg-background text-sm"
            >
              <option value="default">default</option>
            </select>
          </div>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 text-sm border border-border rounded hover:bg-accent"
            >
              Cancel
            </button>
            <button
              type="submit"
              className="px-4 py-2 text-sm bg-primary text-primary-foreground rounded hover:opacity-90"
            >
              Create
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
