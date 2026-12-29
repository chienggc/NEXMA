import type { ElementRef } from "./types.js";
import type { EngineConnection } from "./connection.js";

export interface LocatorDescriptor {
  strategy: string;
  value: string;
  name?: string;
}

export class Locator {
  private readonly connection: EngineConnection;
  private readonly descriptor: LocatorDescriptor;

  constructor(
    connection: EngineConnection,
    descriptor: LocatorDescriptor,
  ) {
    this.connection = connection;
    this.descriptor = descriptor;
  }

  async tap(): Promise<void> {
    const el = await this.resolve();
    await this.connection.send("tap", { elementId: el.elementId });
  }

  async fill(text: string): Promise<void> {
    const el = await this.resolve();
    await this.connection.send("fill", {
      elementId: el.elementId,
      text,
    });
  }

  async clear(): Promise<void> {
    const el = await this.resolve();
    await this.connection.send("clear", { elementId: el.elementId });
  }

  async swipe(direction: "up" | "down" | "left" | "right", durationMs = 300): Promise<void> {
    const el = await this.resolve();
    const b = el.bounds;
    if (!b) throw new Error("Element has no bounds for swipe");
    const cx = b.x + b.width / 2;
    const cy = b.y + b.height / 2;
    const dist = Math.min(b.width, b.height) * 0.6;
    const offsets: Record<string, [number, number, number, number]> = {
      up:    [cx, cy + dist / 2, cx, cy - dist / 2],
      down:  [cx, cy - dist / 2, cx, cy + dist / 2],
      left:  [cx + dist / 2, cy, cx - dist / 2, cy],
      right: [cx - dist / 2, cy, cx + dist / 2, cy],
    };
    const [startX, startY, endX, endY] = offsets[direction];
    await this.connection.send("swipe", { startX, startY, endX, endY, durationMs });
  }

  async getText(): Promise<string | undefined> {
    const el = await this.resolve();
    const result = (await this.connection.send("getText", {
      elementId: el.elementId,
    })) as { text?: string };
    return result.text ?? undefined;
  }

  async isVisible(): Promise<boolean> {
    try {
      const el = await this.resolve();
      const result = (await this.connection.send("isVisible", {
        elementId: el.elementId,
      })) as { visible: boolean };
      return result.visible;
    } catch {
      return false;
    }
  }

  async isEnabled(): Promise<boolean> {
    try {
      const el = await this.resolve();
      const result = (await this.connection.send("isEnabled", {
        elementId: el.elementId,
      })) as { enabled: boolean };
      return result.enabled;
    } catch {
      return false;
    }
  }

  async waitFor(options?: {
    timeout?: number;
  }): Promise<void> {
    await this.connection.send(
      "waitForElement",
      {
        strategy: this.descriptor.strategy,
        value: this.descriptor.value,
        name: this.descriptor.name,
      },
      options?.timeout,
    );
  }

  getDescriptor(): LocatorDescriptor {
    return this.descriptor;
  }

  private async resolve(): Promise<ElementRef> {
    return (await this.connection.send("findElement", {
      strategy: this.descriptor.strategy,
      value: this.descriptor.value,
      name: this.descriptor.name,
    })) as ElementRef;
  }
}
