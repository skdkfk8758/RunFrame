import { create } from "zustand";

type ActivePanel = "main" | "detail" | "terminal";

interface UIState {
  currentProjectId: string | null;
  selectedTaskId: string | null;
  selectedStepId: string | null;
  sidebarOpen: boolean;
  activePanel: ActivePanel;
  setCurrentProjectId: (id: string | null) => void;
  setSelectedTaskId: (id: string | null) => void;
  setSelectedStepId: (id: string | null) => void;
  toggleSidebar: () => void;
  setActivePanel: (panel: ActivePanel) => void;
}

export const useUIStore = create<UIState>((set) => ({
  currentProjectId: null,
  selectedTaskId: null,
  selectedStepId: null,
  sidebarOpen: true,
  activePanel: "main",
  setCurrentProjectId: (id) => set({ currentProjectId: id }),
  setSelectedTaskId: (id) => set({ selectedTaskId: id }),
  setSelectedStepId: (id) => set({ selectedStepId: id }),
  toggleSidebar: () => set((s) => ({ sidebarOpen: !s.sidebarOpen })),
  setActivePanel: (panel) => set({ activePanel: panel }),
}));
