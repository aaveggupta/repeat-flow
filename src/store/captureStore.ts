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

  loadRunningApps: () => Promise<void>;
  toggleAppSelection: (appName: string) => void;
  setSelectedApps: (apps: string[]) => void;
  startCapture: () => Promise<void>;
  stopCapture: () => Promise<void>;
  pollEvents: () => Promise<void>;
  analyzeSession: (sessionId: string) => Promise<void>;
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
      });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  stopCapture: async () => {
    try {
      set({ isLoading: true });
      const session = await captureApi.stopCapture();
      set({
        isCapturing: false,
        currentSession: session,
        isLoading: false,
      });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  pollEvents: async () => {
    try {
      const events = await captureApi.getRecentEvents(50);
      set({ recentEvents: events });
    } catch {
      // Silently fail polling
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

  clearError: () => set({ error: null }),
}));
