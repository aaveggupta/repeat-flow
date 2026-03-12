import { invoke } from "@tauri-apps/api/core";
import type { PermissionStatus } from "@/types";

export async function checkPermissions(): Promise<PermissionStatus> {
  return invoke("check_permissions");
}

export async function requestAccessibilityPermission(): Promise<void> {
  return invoke("request_accessibility_permission");
}

export async function requestScreenRecordingPermission(): Promise<void> {
  return invoke("request_screen_recording_permission");
}

export async function requestInputMonitoringPermission(): Promise<void> {
  return invoke("request_input_monitoring_permission");
}
