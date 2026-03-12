export interface Automation {
  id: string;
  name: string;
  description: string | null;
  steps: import("./steps").WorkflowStep[];
  variables: AutomationVariable[];
  targetApps: string[];
  createdAt: string;
  updatedAt: string;
  runCount: number;
  lastRunAt: string | null;
}

export interface AutomationVariable {
  id: string;
  name: string;
  description: string | null;
  defaultValue: string | null;
  stepIndices: number[];
}

export type RunStatus =
  | "running"
  | "paused"
  | "success"
  | "failed"
  | "cancelled";

export interface RunRecord {
  id: string;
  automationId: string;
  automationName: string;
  startedAt: string;
  completedAt: string | null;
  status: RunStatus;
  failedStep: number | null;
  errorMessage: string | null;
  variablesUsed: Record<string, string>;
}
