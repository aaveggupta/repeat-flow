import { create } from "zustand";
import type { ReplayState } from "@/api/replay";
import * as replayApi from "@/api/replay";

interface ReplayStoreState {
  replayState: ReplayState | null;
  isReplaying: boolean;
  error: string | null;
  pollFailures: number;
  pollDegraded: boolean;

  startReplay: (
    automationId: string,
    variables: Record<string, string>
  ) => Promise<void>;
  approveStep: () => Promise<void>;
  cancelReplay: () => Promise<void>;
  pollState: () => Promise<void>;
  clearError: () => void;
}

export const useReplayStore = create<ReplayStoreState>((set, get) => ({
  replayState: null,
  isReplaying: false,
  error: null,
  pollFailures: 0,
  pollDegraded: false,

  startReplay: async (automationId, variables) => {
    try {
      const state = await replayApi.startReplay(automationId, variables);
      set({ replayState: state, isReplaying: true, error: null, pollFailures: 0, pollDegraded: false });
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
      const prev = get().replayState;
      set({
        isReplaying: false,
        replayState: prev
          ? { ...prev, status: "cancelled", pausedForApproval: false }
          : null,
      });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  pollState: async () => {
    const [stateResult, runningResult] = await Promise.allSettled([
      replayApi.getReplayState(),
      replayApi.isReplaying(),
    ]);

    const updates: Partial<ReplayStoreState> = {};

    if (stateResult.status === "fulfilled") {
      updates.replayState = stateResult.value;
    }
    if (runningResult.status === "fulfilled") {
      updates.isReplaying = runningResult.value;
    }

    const allSucceeded =
      stateResult.status === "fulfilled" && runningResult.status === "fulfilled";
    const allFailed =
      stateResult.status === "rejected" && runningResult.status === "rejected";

    if (allSucceeded) {
      set({ ...updates, pollFailures: 0, pollDegraded: false });
    } else if (allFailed) {
      const failures = get().pollFailures + 1;
      const degraded = failures >= 3;
      if (degraded) {
        console.warn("[replayStore] state polling degraded:", String(stateResult.reason));
      }
      set({ pollFailures: failures, pollDegraded: degraded });
    } else {
      // Partial success: apply what we got.  Increment at half rate so
      // a persistently-failing endpoint eventually surfaces degradation.
      const failures = get().pollFailures + 0.5;
      set({ ...updates, pollFailures: failures, pollDegraded: failures >= 3 });
    }
  },

  clearError: () => set({ error: null }),
}));
