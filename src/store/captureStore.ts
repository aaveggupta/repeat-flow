import { create } from "zustand";
import type { CaptureSession, CapturedEvent, RunningApp } from "@/types";
import type { DetectionResult } from "@/api/capture";
import * as captureApi from "@/api/capture";
import * as windowApi from "@/api/window";

interface CaptureState {
  isCapturing: boolean;
  currentSession: CaptureSession | null;
  recentEvents: CapturedEvent[];
  runningApps: RunningApp[];
  selectedApps: string[];
  detectionResult: DetectionResult | null;
  error: string | null;
  isLoading: boolean;
  pollFailures: number;
  pollDegraded: boolean;

  loadRunningApps: () => Promise<void>;
  toggleAppSelection: (appName: string) => void;
  setSelectedApps: (apps: string[]) => void;
  startCapture: () => Promise<void>;
  stopCapture: () => Promise<boolean>;
  pollEvents: () => Promise<void>;
  analyzeSession: (sessionId: string) => Promise<void>;
  resetSession: () => void;
  clearError: () => void;
}

export const useCaptureStore = create<CaptureState>((set, get) => ({
  isCapturing: false,
  currentSession: null,
  recentEvents: [],
  runningApps: [],
  selectedApps: [],
  detectionResult: null,
  error: null,
  isLoading: false,
  pollFailures: 0,
  pollDegraded: false,

  loadRunningApps: async () => {
    try {
      const apps = await windowApi.listRunningApps();
      set({ runningApps: apps });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  toggleAppSelection: (appName: string) => {
    const { selectedApps } = get();
    if (selectedApps.includes(appName)) {
      set({ selectedApps: selectedApps.filter((a) => a !== appName) });
    } else {
      set({ selectedApps: [...selectedApps, appName] });
    }
  },

  setSelectedApps: (apps: string[]) => {
    set({ selectedApps: apps });
  },

  startCapture: async () => {
    const { selectedApps } = get();
    try {
      set({ isLoading: true, error: null });
      const session = await captureApi.startCapture(selectedApps);
      set({
        isCapturing: true,
        currentSession: session,
        recentEvents: [],
        detectionResult: null,
        isLoading: false,
        pollFailures: 0,
        pollDegraded: false,
      });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  stopCapture: async () => {
    try {
      set({ isLoading: true });
      const session = await captureApi.stopCapture();
      const stopped = session !== null;
      set({
        isCapturing: stopped ? false : get().isCapturing,
        currentSession: session ?? get().currentSession,
        isLoading: false,
      });
      return stopped;
    } catch (e) {
      set({ error: String(e), isLoading: false });
      return false;
    }
  },

  pollEvents: async () => {
    const [eventsResult, sessionResult] = await Promise.allSettled([
      captureApi.getRecentEvents(50),
      captureApi.getCaptureStatus(),
    ]);

    const updates: Partial<CaptureState> = {};

    if (eventsResult.status === "fulfilled") {
      updates.recentEvents = eventsResult.value;
    }
    if (sessionResult.status === "fulfilled") {
      updates.currentSession = sessionResult.value;
      // If backend reports no active session, stop local polling state too.
      if (sessionResult.value === null) {
        updates.isCapturing = false;
      }
    }

    const allSucceeded =
      eventsResult.status === "fulfilled" && sessionResult.status === "fulfilled";
    const allFailed =
      eventsResult.status === "rejected" && sessionResult.status === "rejected";

    if (allSucceeded) {
      set({ ...updates, pollFailures: 0, pollDegraded: false });
    } else if (allFailed) {
      const failures = get().pollFailures + 1;
      const degraded = failures >= 3;
      if (degraded) {
        console.warn("[captureStore] event polling degraded:", String(eventsResult.reason));
      }
      set({ pollFailures: failures, pollDegraded: degraded });
    } else {
      // Partial success: apply what we got.  Increment failures so a
      // persistently-failing endpoint eventually surfaces degradation,
      // but at half the rate of total failure (threshold is 3, so a
      // permanent single-endpoint outage triggers after ~6 polls).
      const failures = get().pollFailures + 0.5;
      set({ ...updates, pollFailures: failures, pollDegraded: failures >= 3 });
    }
  },

  analyzeSession: async (sessionId: string) => {
    try {
      set({ isLoading: true });
      const result = await captureApi.analyzeSession(sessionId);
      set({ detectionResult: result, isLoading: false });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  resetSession: () =>
    set({
      currentSession: null,
      recentEvents: [],
      detectionResult: null,
      error: null,
    }),

  clearError: () => set({ error: null }),
}));
