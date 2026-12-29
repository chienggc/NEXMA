import type { Platform, LocatorOptions, ScreenDef, ElementRef } from "./types.js";
import type { EngineConnection } from "./connection.js";
import { Locator } from "./locator.js";
import { Screen } from "./screen.js";

export class Device {
  private readonly connection: EngineConnection;
  private readonly deviceId: string;
  private readonly platform: Platform;
  private readonly screens = new Map<string, Screen>();

  constructor(connection: EngineConnection, deviceId: string, platform: Platform) {
    this.connection = connection;
    this.deviceId = deviceId;
    this.platform = platform;
  }

  async launch(appId?: string): Promise<void> {
    if (appId) {
      await this.connection.send("launchApp", { appId });
    }
  }

  async terminate(appId?: string): Promise<void> {
    if (appId) {
      await this.connection.send("terminateApp", { appId });
    }
  }

  async screenshot(): Promise<Buffer> {
    const result = (await this.connection.send("screenshot", {})) as {
      data: string;
      format: string;
      size: number;
    };
    return Buffer.from(result.data, "base64");
  }

  async swipe(
    startX: number,
    startY: number,
    endX: number,
    endY: number,
    durationMs = 300,
  ): Promise<void> {
    await this.connection.send("swipe", {
      startX,
      startY,
      endX,
      endY,
      durationMs,
    });
  }

  getByTestId(testId: string): Locator {
    return new Locator(this.connection, {
      strategy: "testId",
      value: testId,
    });
  }

  getByRole(role: string, options?: LocatorOptions): Locator {
    return new Locator(this.connection, {
      strategy: "role",
      value: role,
      name: options?.name,
    });
  }

  getByText(text: string): Locator {
    return new Locator(this.connection, {
      strategy: "text",
      value: text,
    });
  }

  getByLabel(label: string): Locator {
    return new Locator(this.connection, {
      strategy: "label",
      value: label,
    });
  }

  getByPlaceholder(placeholder: string): Locator {
    return new Locator(this.connection, {
      strategy: "placeholder",
      value: placeholder,
    });
  }

  screen(name: string): Screen {
    const existing = this.screens.get(name);
    if (existing) return existing;
    throw new Error(
      `Screen "${name}" not registered. Use device.defineScreen() first.`,
    );
  }

  defineScreen(name: string, elements: ScreenDef): Screen {
    const s = new Screen(this.connection, name, elements);
    this.screens.set(name, s);
    return s;
  }

  getPlatform(): Platform {
    return this.platform;
  }
}
