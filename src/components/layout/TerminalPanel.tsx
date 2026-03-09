import { useCallback, useEffect, useRef } from "react";
import { useTauriEvent } from "@/hooks/useTauriEvent";
import { useUIStore } from "@/lib/store/uiStore";

interface StepOutputPayload {
  step_id: string;
  stream: "stdout" | "stderr";
  line: string;
}

export function TerminalPanel() {
  const selectedStepId = useUIStore((s) => s.selectedStepId);
  const terminalLogs = useUIStore((s) => s.terminalLogs);
  const addTerminalLog = useUIStore((s) => s.addTerminalLog);
  const scrollRef = useRef<HTMLDivElement>(null);
  const autoScrollRef = useRef(true);

  const handleOutput = useCallback(
    (payload: StepOutputPayload) => {
      addTerminalLog(payload.step_id, payload.stream, payload.line);
    },
    [addTerminalLog]
  );

  useTauriEvent<StepOutputPayload>("step:output", handleOutput);

  const logs = selectedStepId ? terminalLogs[selectedStepId] || [] : [];

  // Auto-scroll to bottom when new logs arrive
  useEffect(() => {
    if (autoScrollRef.current && scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [logs.length]);

  // Detect manual scroll to pause auto-scroll
  const handleScroll = useCallback(() => {
    if (scrollRef.current) {
      const { scrollTop, scrollHeight, clientHeight } = scrollRef.current;
      autoScrollRef.current = scrollHeight - scrollTop - clientHeight < 50;
    }
  }, []);

  return (
    <div
      ref={scrollRef}
      onScroll={handleScroll}
      className="h-48 border-t border-border p-4 bg-[hsl(220,20%,5%)] font-mono text-sm overflow-auto"
    >
      {logs.length === 0 ? (
        <p className="text-green-400/50">
          {selectedStepId
            ? "Waiting for output..."
            : "Terminal output will appear here"}
        </p>
      ) : (
        logs.map((log, i) => (
          <div
            key={i}
            className={
              log.stream === "stderr" ? "text-red-400" : "text-green-400"
            }
          >
            {log.line}
          </div>
        ))
      )}
    </div>
  );
}
