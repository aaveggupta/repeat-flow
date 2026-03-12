import { invoke } from "@tauri-apps/api/core";

export interface ReplayState {
  runId: string;
  automationId: string;
  currentStep: number;
  totalSteps: number;
  status: "running" | "paused" | "waitingApproval" | "completed" | "failed" | "cancelled";
  pausedForApproval: boolean;
}

export async function startReplay(
  automationId: string,
  variables: Record<string, string>
): Promise<ReplayState> {
  return invoke("start_replay", { automationId, variables });
}

export async function approveReplayStep(): Promise<void> {
  return invoke("approve_replay_step");
}

export async function cancelReplay(): Promise<void> {
  return invoke("cancel_replay");
}

export async function getReplayState(): Promise<ReplayState | null> {
  return invoke("get_replay_state");
}

export async function isReplaying(): Promise<boolean> {
  return invoke("is_replaying");
}
