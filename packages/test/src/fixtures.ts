import { Device, type Platform } from "@mobileflow/core";

export interface DeviceFixture {
  device: Device;
}

export function createDeviceFixture(
  platform: Platform,
  sessionId?: string,
): DeviceFixture {
  const id = sessionId ?? `session-${Date.now()}`;
  const device = new Device(id, platform);
  return { device };
}
