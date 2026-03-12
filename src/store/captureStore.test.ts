import { describe, it, expect, vi, beforeEach } from "vitest";
import { useCaptureStore } from "./captureStore";

// Mock the Tauri invoke API so store calls don't hit native code.
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

import { invoke } from "@tauri-apps/api/core";
const mockInvoke = vi.mocked(invoke);

beforeEach(() => {
  // Reset store to initial state between tests.
  useCaptureStore.setState({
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
  });
  vi.clearAllMocks();
});

describe("captureStore.pollEvents", () => {
  it("resets failure count on success", async () => {
    // Seed some prior failures.
    useCaptureStore.setState({ pollFailures: 2, pollDegraded: false });
    mockInvoke.mockResolvedValueOnce([]); // getRecentEvents
    mockInvoke.mockResolvedValueOnce(null); // getCaptureStatus

    await useCaptureStore.getState().pollEvents();

    const state = useCaptureStore.getState();
    expect(state.pollFailures).toBe(0);
    expect(state.pollDegraded).toBe(false);
    expect(state.recentEvents).toEqual([]);
  });

  it("increments failure count on error", async () => {
    mockInvoke.mockRejectedValueOnce(new Error("IPC timeout"));
    mockInvoke.mockRejectedValueOnce(new Error("IPC timeout"));

    await useCaptureStore.getState().pollEvents();

    const state = useCaptureStore.getState();
    expect(state.pollFailures).toBe(1);
    expect(state.pollDegraded).toBe(false);
  });

  it("sets pollDegraded after 3 consecutive failures", async () => {
    useCaptureStore.setState({ pollFailures: 2 });
    mockInvoke.mockRejectedValueOnce(new Error("IPC timeout"));
    mockInvoke.mockRejectedValueOnce(new Error("IPC timeout"));

    await useCaptureStore.getState().pollEvents();

    const state = useCaptureStore.getState();
    expect(state.pollFailures).toBe(3);
    expect(state.pollDegraded).toBe(true);
  });

  it("increments failures at half rate on partial success", async () => {
    useCaptureStore.setState({ pollFailures: 2 });
    mockInvoke.mockResolvedValueOnce([{ id: "e1" }]); // getRecentEvents succeeds
    mockInvoke.mockRejectedValueOnce(new Error("status fail")); // getCaptureStatus fails

    await useCaptureStore.getState().pollEvents();

    const state = useCaptureStore.getState();
    expect(state.recentEvents).toEqual([{ id: "e1" }]);
    // Partial success increments at half rate so persistent single-endpoint
    // failure eventually triggers degradation
    expect(state.pollFailures).toBe(2.5);
    expect(state.pollDegraded).toBe(false);
  });

  it("clears current session and capturing flag when backend reports no active session", async () => {
    useCaptureStore.setState({
      isCapturing: true,
      currentSession: {
        id: "s1",
        startedAt: new Date().toISOString(),
        endedAt: null,
        watchedApps: ["Safari"],
        eventCount: 10,
        status: "active",
        droppedEvents: 0,
      },
    });
    mockInvoke.mockResolvedValueOnce([]); // getRecentEvents
    mockInvoke.mockResolvedValueOnce(null); // getCaptureStatus => no active session

    await useCaptureStore.getState().pollEvents();

    const state = useCaptureStore.getState();
    expect(state.currentSession).toBeNull();
    expect(state.isCapturing).toBe(false);
  });

  it("clears degraded state on recovery", async () => {
    useCaptureStore.setState({ pollFailures: 5, pollDegraded: true });
    mockInvoke.mockResolvedValueOnce([]); // getRecentEvents
    mockInvoke.mockResolvedValueOnce(null); // getCaptureStatus

    await useCaptureStore.getState().pollEvents();

    const state = useCaptureStore.getState();
    expect(state.pollFailures).toBe(0);
    expect(state.pollDegraded).toBe(false);
  });
});

describe("captureStore.startCapture", () => {
  it("sets error on failure", async () => {
    mockInvoke.mockRejectedValueOnce("Accessibility denied");

    await useCaptureStore.getState().startCapture();

    const state = useCaptureStore.getState();
    expect(state.error).toBe("Accessibility denied");
    expect(state.isCapturing).toBe(false);
    expect(state.isLoading).toBe(false);
  });
});

describe("captureStore.stopCapture", () => {
  it("clears capturing flag on success", async () => {
    useCaptureStore.setState({ isCapturing: true });
    mockInvoke.mockResolvedValueOnce({ id: "s1", eventCount: 10 });

    const stopped = await useCaptureStore.getState().stopCapture();

    const state = useCaptureStore.getState();
    expect(stopped).toBe(true);
    expect(state.isCapturing).toBe(false);
    expect(state.isLoading).toBe(false);
  });

  it("returns false and keeps capture state when backend returns null", async () => {
    useCaptureStore.setState({
      isCapturing: true,
      currentSession: {
        id: "s1",
        startedAt: new Date().toISOString(),
        endedAt: null,
        watchedApps: ["Safari"],
        eventCount: 1,
        status: "active",
        droppedEvents: 0,
      },
    });
    mockInvoke.mockResolvedValueOnce(null);

    const stopped = await useCaptureStore.getState().stopCapture();

    const state = useCaptureStore.getState();
    expect(stopped).toBe(false);
    expect(state.isCapturing).toBe(true);
    expect(state.currentSession?.id).toBe("s1");
    expect(state.isLoading).toBe(false);
  });
});
