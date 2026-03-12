import { invoke } from "@tauri-apps/api/core";
import type { CaptureSession, CapturedEvent } from "@/types";

export interface DetectionResult {
  isRepetitive: boolean;
  confidence: number;
  repetitionCount: number;
  suggestedSteps: import("@/types").WorkflowStep[];
  variableIndices: number[];
}

export async function startCapture(
  watchedApps: string[]
): Promise<CaptureSession> {
  return invoke("start_capture", { watchedApps });
}

export async function stopCapture(): Promise<CaptureSession | null> {
  return invoke("stop_capture");
}

export async function getCaptureStatus(): Promise<CaptureSession | null> {
  return invoke("get_capture_status");
}

export async function getRecentEvents(
  limit?: number
): Promise<CapturedEvent[]> {
  return invoke("get_recent_events", { limit });
}

export async function isCapturing(): Promise<boolean> {
  return invoke("is_capturing");
}

export async function analyzeSession(
  sessionId: string
): Promise<DetectionResult> {
  return invoke("analyze_session", { sessionId });
}
