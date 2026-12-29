import type {
  Platform,
  DeviceInfo,
  LocatorOptions,
  ScreenDef,
  GestureDirection,
} from "./types.js";
import { Locator } from "./locator.js";
import { Screen } from "./screen.js";

export class Device {
  private readonly sessionId: string;
  private readonly platform: Platform;
  private readonly screens = new Map<string, Screen>();

  constructor(sessionId: string, platform: Platform) {
    this.sessionId = sessionId;
    this.platform = platform;
  }

  async launch(appId?: string): Promise<void> {
    void appId;
    // Stub: sends launch command to Rust engine
    throw new Error("Not connected to MobileFlow engine");
  }

  async terminate(appId?: string): Promise<void> {
    void appId;
    // Stub: sends terminate command to Rust engine
    throw new Error("Not connected to MobileFlow engine");
  }

  async info(): Promise<DeviceInfo> {
    // Stub: queries device info from Rust engine
    throw new Error("Not connected to MobileFlow engine");
  }

  async screenshot(): Promise<Buffer> {
    // Stub: captures full device screenshot
    throw new Error("Not connected to MobileFlow engine");
  }

  async swipe(direction: GestureDirection): Promise<void> {
    void direction;
    throw new Error("Not connected to MobileFlow engine");
  }

  async back(): Promise<void> {
    throw new Error("Not connected to MobileFlow engine");
  }

  getByTestId(testId: string): Locator {
    return new Locator(this.sessionId, {
      strategy: "testId" as const,
      value: testId,
    });
  }

  getByRole(role: string, options?: LocatorOptions): Locator {
    return new Locator(this.sessionId, {
      strategy: "role" as const,
      value: role,
      options: options ? { exact: options.exact } : undefined,
    });
  }

  getByText(text: string, options?: LocatorOptions): Locator {
    return new Locator(this.sessionId, {
      strategy: "text" as const,
      value: text,
      options: options ? { exact: options.exact } : undefined,
    });
  }

  getByLabel(label: string, options?: LocatorOptions): Locator {
    return new Locator(this.sessionId, {
      strategy: "label" as const,
      value: label,
      options: options ? { exact: options.exact } : undefined,
    });
  }

  getByPlaceholder(placeholder: string, options?: LocatorOptions): Locator {
    return new Locator(this.sessionId, {
      strategy: "placeholder" as const,
      value: placeholder,
      options: options ? { exact: options.exact } : undefined,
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
    const s = new Screen(this.sessionId, name, elements);
    this.screens.set(name, s);
    return s;
  }

  getPlatform(): Platform {
    return this.platform;
  }

  getSessionId(): string {
    return this.sessionId;
  }
}
