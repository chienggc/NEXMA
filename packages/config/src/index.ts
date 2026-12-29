import type { NEXMAConfig } from "@nexma/core";
import { defineConfig } from "@nexma/core";
import { DEFAULT_CONFIG, type FullConfig } from "./schema.js";

export { defineConfig };
export { DEFAULT_CONFIG, type FullConfig } from "./schema.js";

export function resolveConfig(
  userConfig: NEXMAConfig,
): FullConfig {
  return {
    project: userConfig.project ?? DEFAULT_CONFIG.project,
    platforms: userConfig.platforms,
    timeout: {
      ...DEFAULT_CONFIG.timeout,
      ...(userConfig.timeout != null
        ? { default: userConfig.timeout, action: userConfig.timeout }
        : {}),
    },
    expect: {
      timeout: userConfig.expect?.timeout ?? DEFAULT_CONFIG.expect.timeout,
    },
    execution: {
      ...DEFAULT_CONFIG.execution,
      ...userConfig.execution,
    },
    devices: userConfig.devices ?? {},
  };
}
