import { describe, it, expect, vi, beforeEach } from "vitest";
import { useReplayStore } from "./replayStore";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

import { invoke } from "@tauri-apps/api/core";
const mockInvoke = vi.mocked(invoke);

beforeEach(() => {
  useReplayStore.setState({
    replayState: null,
    isReplaying: false,
    error: null,
    pollFailures: 0,
    pollDegraded: false,
  });
  vi.clearAllMocks();
});

describe("replayStore.pollState", () => {
  it("resets failure count on success", async () => {
    useReplayStore.setState({ pollFailures: 2 });
    // getReplayState and isReplaying are two sequential invokes.
    mockInvoke
      .mockResolvedValueOnce({ status: "running", currentStep: 1 })
      .mockResolvedValueOnce(true);

    await useReplayStore.getState().pollState();

    const state = useReplayStore.getState();
    expect(state.pollFailures).toBe(0);
    expect(state.pollDegraded).toBe(false);
    expect(state.isReplaying).toBe(true);
  });

  it("increments failure count on error", async () => {
    mockInvoke.mockRejectedValueOnce(new Error("backend down"));
    mockInvoke.mockRejectedValueOnce(new Error("backend down"));

    await useReplayStore.getState().pollState();

    const state = useReplayStore.getState();
    expect(state.pollFailures).toBe(1);
    expect(state.pollDegraded).toBe(false);
  });

  it("increments failures at half rate on partial success", async () => {
    useReplayStore.setState({ pollFailures: 2 });
    mockInvoke.mockResolvedValueOnce({ status: "running", currentStep: 2 }); // getReplayState
    mockInvoke.mockRejectedValueOnce(new Error("isReplaying failed")); // isReplaying

    await useReplayStore.getState().pollState();

    const state = useReplayStore.getState();
    expect(state.replayState).toEqual({ status: "running", currentStep: 2 });
    // Partial success increments at half rate
    expect(state.pollFailures).toBe(2.5);
    expect(state.pollDegraded).toBe(false);
  });

  it("sets pollDegraded after 3 consecutive failures", async () => {
    useReplayStore.setState({ pollFailures: 2 });
    mockInvoke.mockRejectedValueOnce(new Error("backend down"));
    mockInvoke.mockRejectedValueOnce(new Error("backend down"));

    await useReplayStore.getState().pollState();

    const state = useReplayStore.getState();
    expect(state.pollFailures).toBe(3);
    expect(state.pollDegraded).toBe(true);
  });

  it("clears degraded state on recovery", async () => {
    useReplayStore.setState({ pollFailures: 5, pollDegraded: true });
    mockInvoke
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce(false);

    await useReplayStore.getState().pollState();

    const state = useReplayStore.getState();
    expect(state.pollFailures).toBe(0);
    expect(state.pollDegraded).toBe(false);
    expect(state.isReplaying).toBe(false);
  });
});

describe("replayStore.startReplay", () => {
  it("sets replaying state on success", async () => {
    mockInvoke.mockResolvedValueOnce({
      runId: "r1",
      automationId: "a1",
      currentStep: 0,
      totalSteps: 3,
      status: "running",
      pausedForApproval: false,
    });

    await useReplayStore.getState().startReplay("a1", {});

    const state = useReplayStore.getState();
    expect(state.isReplaying).toBe(true);
    expect(state.error).toBeNull();
  });

  it("sets error on failure", async () => {
    mockInvoke.mockRejectedValueOnce("replay already running");

    await useReplayStore.getState().startReplay("a1", {});

    const state = useReplayStore.getState();
    expect(state.error).toBe("replay already running");
  });
});

describe("replayStore.cancelReplay", () => {
  it("clears replaying flag on success", async () => {
    useReplayStore.setState({ isReplaying: true });
    mockInvoke.mockResolvedValueOnce(undefined);

    await useReplayStore.getState().cancelReplay();

    expect(useReplayStore.getState().isReplaying).toBe(false);
  });
});
