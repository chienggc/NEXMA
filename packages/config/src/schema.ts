import type {
  Platform,
  TimeoutConfig,
  ExecutionConfig,
  DevicePlatformConfig,
} from "@mobileflow/core";

export interface FullConfig {
  project: string;
  platforms: Platform[];
  timeout: TimeoutConfig;
  expect: { timeout: number };
  execution: ExecutionConfig;
  devices: {
    android?: DevicePlatformConfig;
    ios?: DevicePlatformConfig;
  };
}

export const DEFAULT_CONFIG: FullConfig = {
  project: "MobileFlow Project",
  platforms: [],
  timeout: {
    default: 10000,
    action: 5000,
    navigation: 15000,
    assertion: 5000,
  },
  expect: {
    timeout: 5000,
  },
  execution: {
    workers: 1,
    retries: 0,
    screenshot: "on-failure",
    video: "off",
  },
  devices: {},
};
