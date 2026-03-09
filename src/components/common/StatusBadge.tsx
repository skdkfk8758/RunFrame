import { cn } from "@/lib/utils";

const statusColors: Record<string, string> = {
  Draft: "bg-gray-700/50 text-gray-300",
  Queued: "bg-blue-900/50 text-blue-300",
  Running: "bg-yellow-900/50 text-yellow-300",
  Blocked: "bg-orange-900/50 text-orange-300",
  Done: "bg-green-900/50 text-green-300",
  Failed: "bg-red-900/50 text-red-300",
  Cancelled: "bg-gray-800/50 text-gray-400",
  Pending: "bg-gray-700/50 text-gray-300",
  Available: "bg-green-900/50 text-green-300",
  Unavailable: "bg-gray-800/50 text-gray-400",
  Error: "bg-red-900/50 text-red-300",
};

interface StatusBadgeProps {
  status: string;
}

export function StatusBadge({ status }: StatusBadgeProps) {
  return (
    <span
      className={cn(
        "px-2 py-0.5 rounded-full text-xs font-medium",
        statusColors[status] ?? "bg-gray-700/50 text-gray-300",
      )}
    >
      {status}
    </span>
  );
}
