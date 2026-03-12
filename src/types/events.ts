export type EventType =
  | "mouseClick"
  | "mouseDoubleClick"
  | "mouseRightClick"
  | "keyPress"
  | "keyCombo"
  | "textInput"
  | "windowFocus"
  | "windowClose"
  | "scroll"
  | "dragDrop";

export interface Coordinates {
  x: number;
  y: number;
}

export interface EventTarget {
  role: string | null;
  title: string | null;
  label: string | null;
  identifier: string | null;
  hierarchy: string[];
}

export interface CapturedEvent {
  id: string;
  sessionId: string;
  timestamp: string;
  eventType: EventType;
  target: EventTarget | null;
  value: string | null;
  windowTitle: string;
  appName: string;
  coordinates: Coordinates | null;
}

export type SessionStatus = "active" | "completed" | "cancelled";

export interface CaptureSession {
  id: string;
  startedAt: string;
  endedAt: string | null;
  watchedApps: string[];
  eventCount: number;
  status: SessionStatus;
  droppedEvents: number;
}
