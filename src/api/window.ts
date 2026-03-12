import { invoke } from "@tauri-apps/api/core";
import type { RunningApp } from "@/types";

export async function listRunningApps(): Promise<RunningApp[]> {
  return invoke("list_running_apps");
}
