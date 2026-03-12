import { invoke } from "@tauri-apps/api/core";
import type { Automation, AutomationVariable, RunRecord, WorkflowStep } from "@/types";

export async function createAutomation(params: {
  name: string;
  description?: string;
  steps: WorkflowStep[];
  variables: AutomationVariable[];
  targetApps: string[];
}): Promise<Automation> {
  return invoke("create_automation", params);
}

export async function updateAutomation(params: {
  id: string;
  name: string;
  description?: string;
  steps: WorkflowStep[];
  variables: AutomationVariable[];
  targetApps: string[];
}): Promise<Automation> {
  return invoke("update_automation", params);
}

export async function getAutomation(id: string): Promise<Automation> {
  return invoke("get_automation", { id });
}

export async function listAutomations(): Promise<Automation[]> {
  return invoke("list_automations");
}

export async function deleteAutomation(id: string): Promise<void> {
  return invoke("delete_automation", { id });
}

export async function listRunHistory(
  limit?: number
): Promise<RunRecord[]> {
  return invoke("list_run_history", { limit });
}

export async function getAutomationRuns(
  automationId: string
): Promise<RunRecord[]> {
  return invoke("get_automation_runs", { automationId });
}
