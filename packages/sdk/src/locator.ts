import type { LocatorStrategy, GestureDirection, ElementInfo } from "./types.js";

export interface LocatorDescriptor {
  strategy: LocatorStrategy;
  value: string;
  options?: { exact?: boolean };
}

export class Locator {
  private readonly sessionId: string;
  private readonly descriptor: LocatorDescriptor;

  constructor(sessionId: string, descriptor: LocatorDescriptor) {
    this.sessionId = sessionId;
    this.descriptor = descriptor;
  }

  async tap(): Promise<void> {
    await this.resolveAndExecute("tap");
  }

  async doubleTap(): Promise<void> {
    await this.resolveAndExecute("doubleTap");
  }

  async longPress(durationMs?: number): Promise<void> {
    await this.resolveAndExecute("longPress", { durationMs });
  }

  async fill(text: string): Promise<void> {
    await this.resolveAndExecute("fill", { text });
  }

  async clear(): Promise<void> {
    await this.resolveAndExecute("clear");
  }

  async swipe(direction: GestureDirection): Promise<void> {
    await this.resolveAndExecute("swipe", { direction });
  }

  async screenshot(): Promise<Buffer> {
    const result = await this.resolveAndExecute("screenshot");
    return result as unknown as Buffer;
  }

  async getAttribute(name: string): Promise<string | null> {
    const result = await this.resolveAndExecute("getAttribute", { name });
    return result as unknown as string | null;
  }

  async getText(): Promise<string> {
    const result = await this.resolveAndExecute("getText");
    return result as unknown as string;
  }

  async isVisible(): Promise<boolean> {
    const result = await this.resolveAndExecute("isVisible");
    return result as unknown as boolean;
  }

  async isEnabled(): Promise<boolean> {
    const result = await this.resolveAndExecute("isEnabled");
    return result as unknown as boolean;
  }

  async getInfo(): Promise<ElementInfo> {
    const result = await this.resolveAndExecute("getInfo");
    return result as unknown as ElementInfo;
  }

  async waitFor(options?: { state?: "visible" | "hidden"; timeout?: number }): Promise<void> {
    await this.resolveAndExecute("waitFor", options);
  }

  private async resolveAndExecute(
    _command: string,
    _payload?: Record<string, unknown>,
  ): Promise<unknown> {
    // Stub: in production, sends a command to the Rust engine via IPC.
    // The engine resolves the locator, performs auto-waiting, then executes.
    throw new Error(
      `Not connected to MobileFlow engine. Command: ${_command}, ` +
      `Locator: ${this.descriptor.strategy}=${this.descriptor.value}, ` +
      `Session: ${this.sessionId}`,
    );
  }
}
