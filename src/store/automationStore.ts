import { create } from "zustand";
import type { Automation, RunRecord } from "@/types";
import * as automationApi from "@/api/automation";

interface AutomationState {
  automations: Automation[];
  currentAutomation: Automation | null;
  runHistory: RunRecord[];
  isLoading: boolean;
  error: string | null;

  loadAutomations: () => Promise<void>;
  loadAutomation: (id: string) => Promise<void>;
  createAutomation: (params: Parameters<typeof automationApi.createAutomation>[0]) => Promise<Automation>;
  deleteAutomation: (id: string) => Promise<void>;
  loadRunHistory: (limit?: number) => Promise<void>;
  loadAutomationRuns: (automationId: string) => Promise<void>;
  clearError: () => void;
}

export const useAutomationStore = create<AutomationState>((set) => ({
  automations: [],
  currentAutomation: null,
  runHistory: [],
  isLoading: false,
  error: null,

  loadAutomations: async () => {
    try {
      set({ isLoading: true });
      const automations = await automationApi.listAutomations();
      set({ automations, isLoading: false, error: null });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  loadAutomation: async (id: string) => {
    try {
      set({ isLoading: true });
      const automation = await automationApi.getAutomation(id);
      set({ currentAutomation: automation, isLoading: false, error: null });
    } catch (e) {
      set({ currentAutomation: null, error: String(e), isLoading: false });
    }
  },

  createAutomation: async (params) => {
    try {
      set({ isLoading: true });
      const automation = await automationApi.createAutomation(params);
      set((state) => ({
        automations: [automation, ...state.automations],
        isLoading: false,
        error: null,
      }));
      return automation;
    } catch (e) {
      set({ error: String(e), isLoading: false });
      throw e;
    }
  },

  deleteAutomation: async (id: string) => {
    try {
      await automationApi.deleteAutomation(id);
      set((state) => ({
        automations: state.automations.filter((a) => a.id !== id),
        error: null,
      }));
    } catch (e) {
      set({ error: String(e) });
      throw e;
    }
  },

  loadRunHistory: async (limit?: number) => {
    try {
      const runs = await automationApi.listRunHistory(limit);
      set({ runHistory: runs });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  loadAutomationRuns: async (automationId: string) => {
    try {
      const runs = await automationApi.getAutomationRuns(automationId);
      set({ runHistory: runs });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  clearError: () => set({ error: null }),
}));
