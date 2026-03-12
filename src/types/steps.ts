export type StepAction =
  | { click: { x: number; y: number } }
  | { doubleClick: { x: number; y: number } }
  | { rightClick: { x: number; y: number } }
  | { type: { text: string } }
  | { keyCombo: { keys: string[] } }
  | { scroll: { dx: number; dy: number } }
  | { focusWindow: { windowTitle: string } }
  | { wait: { milliseconds: number } };

export interface ElementSelector {
  role: string | null;
  title: string | null;
  label: string | null;
  identifier: string | null;
  hierarchy: string[];
  fallbackCoordinates: [number, number] | null;
}

export interface WorkflowStep {
  index: number;
  action: StepAction;
  description: string;
  targetApp: string;
  targetElement: ElementSelector | null;
  isCritical: boolean;
  isVariable: boolean;
  variableName: string | null;
}

export function getActionName(action: StepAction): string {
  if ("click" in action) return "Click";
  if ("doubleClick" in action) return "Double-click";
  if ("rightClick" in action) return "Right-click";
  if ("type" in action) return "Type";
  if ("keyCombo" in action) return "Key combo";
  if ("scroll" in action) return "Scroll";
  if ("focusWindow" in action) return "Switch window";
  if ("wait" in action) return "Wait";
  return "Unknown";
}
