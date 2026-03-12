export interface WindowBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AppWindow {
  windowId: number;
  appName: string;
  windowTitle: string;
  appPid: number;
  bounds: WindowBounds;
  isOnScreen: boolean;
}

export interface RunningApp {
  name: string;
  bundleId: string | null;
  pid: number;
  windows: AppWindow[];
}

export interface PermissionStatus {
  accessibility: boolean;
  screenRecording: boolean;
  inputMonitoring: boolean;
}
