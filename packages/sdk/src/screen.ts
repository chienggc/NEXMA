import type { ScreenDef, ScreenElementDef, Platform } from "./types.js";
import type { EngineConnection } from "./connection.js";
import { Locator, type LocatorDescriptor } from "./locator.js";

export class Screen {
  private readonly connection: EngineConnection;
  private readonly name: string;
  private readonly elements: ScreenDef;
  private currentPlatform?: Platform;

  constructor(connection: EngineConnection, name: string, elements: ScreenDef) {
    this.connection = connection;
    this.name = name;
    this.elements = elements;
  }

  setPlatform(platform: Platform): void {
    this.currentPlatform = platform;
  }

  get(elementName: string): Locator {
    const def = this.elements[elementName];
    if (!def) {
      throw new Error(
        `Element "${elementName}" not found in screen "${this.name}". ` +
          `Available: ${Object.keys(this.elements).join(", ")}`,
      );
    }

    const resolved = this.resolvePlatformDef(def);
    const descriptor = Screen.defToDescriptor(resolved);
    return new Locator(this.connection, descriptor);
  }

  private resolvePlatformDef(def: ScreenElementDef): ScreenElementDef {
    if (!this.currentPlatform) return def;
    if ((this.currentPlatform as Platform) === ("android" as Platform) && def.android)
      return def.android;
    if ((this.currentPlatform as Platform) === ("ios" as Platform) && def.ios) return def.ios;
    return def;
  }

  private static defToDescriptor(def: ScreenElementDef): LocatorDescriptor {
    if (def.testId) {
      return { strategy: "testId", value: def.testId };
    }
    if (def.role) {
      return {
        strategy: "role",
        value: def.role,
        name: def.name,
      };
    }
    if (def.text) {
      return { strategy: "text", value: def.text };
    }
    if (def.label) {
      return { strategy: "label", value: def.label };
    }
    if (def.placeholder) {
      return { strategy: "placeholder", value: def.placeholder };
    }
    throw new Error(
      "Screen element definition must have at least one locator property",
    );
  }
}
