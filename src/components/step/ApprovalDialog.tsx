import { useState } from "react";

interface ApprovalDialogProps {
  open: boolean;
  stepId: string;
  onClose: () => void;
  onApprove?: (stepId: string, comment: string) => void;
  onReject?: (stepId: string, comment: string) => void;
}

export function ApprovalDialog({
  open,
  stepId,
  onClose,
  onApprove,
  onReject,
}: ApprovalDialogProps) {
  const [comment, setComment] = useState("");

  if (!open) return null;

  const handleApprove = () => {
    onApprove?.(stepId, comment);
    setComment("");
    onClose();
  };

  const handleReject = () => {
    onReject?.(stepId, comment);
    setComment("");
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
      <div className="bg-background border border-border rounded-lg p-6 w-96 shadow-lg">
        <h3 className="text-lg font-semibold mb-4">Step Approval</h3>
        <div className="mb-4">
          <label className="block text-sm font-medium mb-1">Comment</label>
          <textarea
            value={comment}
            onChange={(e) => setComment(e.target.value)}
            className="w-full px-3 py-2 border border-input rounded bg-background text-sm"
            placeholder="Optional comment..."
            rows={3}
          />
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
            type="button"
            onClick={handleReject}
            className="px-4 py-2 text-sm bg-destructive text-destructive-foreground rounded hover:opacity-90"
          >
            Reject
          </button>
          <button
            type="button"
            onClick={handleApprove}
            className="px-4 py-2 text-sm bg-primary text-primary-foreground rounded hover:opacity-90"
          >
            Approve
          </button>
        </div>
      </div>
    </div>
  );
}
