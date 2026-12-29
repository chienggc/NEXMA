import { test as vitest } from "vitest";
import {
  Device,
  EngineConnection,
  type NEXMAConfig,
  type Platform,
} from "@nexma/core";
import { registerMatchers } from "./matchers.js";

export interface DeviceFixture {
  device: Device;
}

let sharedConnection: EngineConnection | null = null;

async function resolveConfig(): Promise<NEXMAConfig> {
  const defaults: NEXMAConfig = {
    platforms: ["android" as Platform],
    timeout: 30_000,
    expect: { timeout: 5_000 },
  };

  try {
    const { default: userConfig } = await import(
      `${process.cwd()}/nexma.config.ts`
    );
    return { ...defaults, ...userConfig };
  } catch {
    try {
      const { default: userConfig } = await import(
        `${process.cwd()}/nexma.config.js`
      );
      return { ...defaults, ...userConfig };
    } catch {
      return defaults;
    }
  }
}

export const test = vitest.extend<DeviceFixture>({
  // eslint-disable-next-line no-empty-pattern
  device: async ({}, use) => {
    const config = await resolveConfig();

    const platform = config.platforms[0] ?? ("android" as Platform);
    const deviceConfig =
      platform === ("android" as Platform)
        ? config.devices?.android
        : config.devices?.ios;

    if (!sharedConnection) {
      sharedConnection = new EngineConnection({
        binaryPath: config.enginePath,
        platform,
        device: deviceConfig?.device,
        app: deviceConfig?.appId ?? deviceConfig?.bundleId,
        timeout: config.timeout,
      });
      const sessionId = await sharedConnection.start();
      registerMatchers(config.expect?.timeout ?? 5_000);
    }

    const device = new Device(
      sharedConnection,
      sharedConnection.getSessionId(),
      platform,
    );

    await use(device);
  },
});
