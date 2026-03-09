import { create } from "zustand";

type ActivePanel = "main" | "detail" | "terminal";

interface UIState {
  selectedTaskId: string | null;
  selectedStepId: string | null;
  sidebarOpen: boolean;
  activePanel: ActivePanel;
  setSelectedTaskId: (id: string | null) => void;
  setSelectedStepId: (id: string | null) => void;
  toggleSidebar: () => void;
  setActivePanel: (panel: ActivePanel) => void;
}

export const useUIStore = create<UIState>((set) => ({
  selectedTaskId: null,
  selectedStepId: null,
  sidebarOpen: true,
  activePanel: "main",
  setSelectedTaskId: (id) => set({ selectedTaskId: id }),
  setSelectedStepId: (id) => set({ selectedStepId: id }),
  toggleSidebar: () => set((s) => ({ sidebarOpen: !s.sidebarOpen })),
  setActivePanel: (panel) => set({ activePanel: panel }),
}));
