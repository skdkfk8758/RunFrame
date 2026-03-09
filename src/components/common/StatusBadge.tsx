import { cn } from "@/lib/utils";

const statusColors: Record<string, string> = {
  Draft: "bg-gray-200 text-gray-700",
  Queued: "bg-blue-100 text-blue-700",
  Running: "bg-yellow-100 text-yellow-700",
  Blocked: "bg-orange-100 text-orange-700",
  Done: "bg-green-100 text-green-700",
  Failed: "bg-red-100 text-red-700",
  Cancelled: "bg-gray-100 text-gray-500",
  Pending: "bg-gray-200 text-gray-700",
  Available: "bg-green-100 text-green-700",
  Unavailable: "bg-gray-100 text-gray-500",
  Error: "bg-red-100 text-red-700",
};

interface StatusBadgeProps {
  status: string;
}

export function StatusBadge({ status }: StatusBadgeProps) {
  return (
    <span
      className={cn(
        "px-2 py-0.5 rounded-full text-xs font-medium",
        statusColors[status] ?? "bg-gray-200 text-gray-700",
      )}
    >
      {status}
    </span>
  );
}
