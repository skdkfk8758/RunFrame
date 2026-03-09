import { create } from "zustand";

type ActivePanel = "main" | "detail" | "terminal";

interface UIState {
  currentProjectId: string | null;
  selectedTaskId: string | null;
  selectedStepId: string | null;
  sidebarOpen: boolean;
  activePanel: ActivePanel;
  terminalLogs: Record<string, Array<{ stream: "stdout" | "stderr"; line: string }>>;
  setCurrentProjectId: (id: string | null) => void;
  setSelectedTaskId: (id: string | null) => void;
  setSelectedStepId: (id: string | null) => void;
  toggleSidebar: () => void;
  setActivePanel: (panel: ActivePanel) => void;
  addTerminalLog: (stepId: string, stream: "stdout" | "stderr", line: string) => void;
  clearTerminalLogs: (stepId: string) => void;
}

export const useUIStore = create<UIState>((set) => ({
  currentProjectId: null,
  selectedTaskId: null,
  selectedStepId: null,
  sidebarOpen: true,
  activePanel: "main",
  setCurrentProjectId: (id) => set({ currentProjectId: id }),
  setSelectedTaskId: (id) => set({ selectedTaskId: id, selectedStepId: null }),
  setSelectedStepId: (id) => set({ selectedStepId: id }),
  toggleSidebar: () => set((s) => ({ sidebarOpen: !s.sidebarOpen })),
  setActivePanel: (panel) => set({ activePanel: panel }),
  terminalLogs: {},
  addTerminalLog: (stepId, stream, line) =>
    set((state) => {
      const MAX_LINES = 10000;
      const existing = state.terminalLogs[stepId] || [];
      const updated = [...existing, { stream, line }];
      return {
        terminalLogs: {
          ...state.terminalLogs,
          [stepId]: updated.length > MAX_LINES ? updated.slice(-MAX_LINES) : updated,
        },
      };
    }),
  clearTerminalLogs: (stepId) =>
    set((state) => {
      const { [stepId]: _, ...rest } = state.terminalLogs;
      return { terminalLogs: rest };
    }),
}));
