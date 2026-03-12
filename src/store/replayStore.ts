import { create } from "zustand";
import type { ReplayState } from "@/api/replay";
import * as replayApi from "@/api/replay";

interface ReplayStoreState {
  replayState: ReplayState | null;
  isReplaying: boolean;
  error: string | null;

  startReplay: (
    automationId: string,
    variables: Record<string, string>
  ) => Promise<void>;
  approveStep: () => Promise<void>;
  cancelReplay: () => Promise<void>;
  pollState: () => Promise<void>;
  clearError: () => void;
}

export const useReplayStore = create<ReplayStoreState>((set) => ({
  replayState: null,
  isReplaying: false,
  error: null,

  startReplay: async (automationId, variables) => {
    try {
      const state = await replayApi.startReplay(automationId, variables);
      set({ replayState: state, isReplaying: true, error: null });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  approveStep: async () => {
    try {
      await replayApi.approveReplayStep();
    } catch (e) {
      set({ error: String(e) });
    }
  },

  cancelReplay: async () => {
    try {
      await replayApi.cancelReplay();
      set({ isReplaying: false });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  pollState: async () => {
    try {
      const state = await replayApi.getReplayState();
      const isReplaying = await replayApi.isReplaying();
      set({ replayState: state, isReplaying });
    } catch {
      // Silently fail polling
    }
  },

  clearError: () => set({ error: null }),
}));
