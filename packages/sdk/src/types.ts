export enum Platform {
  Android = "android",
  iOS = "ios",
  Mock = "mock",
}

export enum LocatorStrategy {
  TestId = "testId",
  AccessibilityLabel = "accessibilityLabel",
  Role = "role",
  Text = "text",
  Label = "label",
  Placeholder = "placeholder",
  XPath = "xpath",
}

export enum GestureDirection {
  Up = "up",
  Down = "down",
  Left = "left",
  Right = "right",
}

export interface LocatorOptions {
  name?: string;
  exact?: boolean;
}

export interface ScreenElementDef {
  testId?: string;
  role?: string;
  name?: string;
  text?: string;
  label?: string;
  placeholder?: string;
  android?: Omit<ScreenElementDef, "android" | "ios">;
  ios?: Omit<ScreenElementDef, "android" | "ios">;
}

export interface ScreenDef {
  [elementName: string]: ScreenElementDef;
}

export interface DeviceInfo {
  id: string;
  name: string;
  platform: Platform;
  osVersion: string;
  isEmulator: boolean;
}

export interface ElementRef {
  elementId: string;
  sessionId: string;
  bounds?: { x: number; y: number; width: number; height: number };
  text?: string;
  label?: string;
  role?: string;
  enabled: boolean;
  visible: boolean;
}

export interface ElementInfo {
  elementId: string;
  text: string;
  label: string;
  role: string;
  testId: string;
  visible: boolean;
  enabled: boolean;
  bounds: { x: number; y: number; width: number; height: number };
}

export interface TimeoutConfig {
  default: number;
  action: number;
  navigation: number;
  assertion: number;
}

export interface ExecutionConfig {
  workers: number;
  retries: number;
  screenshot: "on-failure" | "always" | "off";
  video: "on-failure" | "always" | "off";
}

export interface DevicePlatformConfig {
  appId?: string;
  bundleId?: string;
  device?: string;
}

export interface NEXMAConfig {
  project?: string;
  platforms: Platform[];
  timeout?: number;
  expect?: { timeout?: number };
  execution?: Partial<ExecutionConfig>;
  devices?: {
    android?: DevicePlatformConfig;
    ios?: DevicePlatformConfig;
  };
  enginePath?: string;
}

export interface ProtocolRequest {
  protocolVersion: string;
  sessionId: string;
  requestId: string;
  command: string;
  payload: Record<string, unknown>;
}

export interface ProtocolResponse {
  protocolVersion: string;
  requestId: string;
  success: boolean;
  data?: unknown;
  error?: { code: string; message: string };
}
