import type { ScreenDef, ScreenElementDef, LocatorStrategy } from "./types.js";
import { Locator, type LocatorDescriptor } from "./locator.js";

export class Screen {
  private readonly sessionId: string;
  private readonly name: string;
  private readonly elements: ScreenDef;

  constructor(sessionId: string, name: string, elements: ScreenDef) {
    this.sessionId = sessionId;
    this.name = name;
    this.elements = elements;
  }

  get(elementName: string): Locator {
    const def = this.elements[elementName];
    if (!def) {
      throw new Error(
        `Element "${elementName}" not found in screen "${this.name}". ` +
        `Available: ${Object.keys(this.elements).join(", ")}`,
      );
    }
    const descriptor = Screen.defToDescriptor(def);
    return new Locator(this.sessionId, descriptor);
  }

  private static defToDescriptor(def: ScreenElementDef): LocatorDescriptor {
    if (def.testId) {
      return { strategy: "testId" as LocatorStrategy, value: def.testId };
    }
    if (def.role) {
      return {
        strategy: "role" as LocatorStrategy,
        value: def.role,
        options: def.name ? { exact: true } : undefined,
      };
    }
    if (def.text) {
      return { strategy: "text" as LocatorStrategy, value: def.text };
    }
    if (def.label) {
      return { strategy: "label" as LocatorStrategy, value: def.label };
    }
    if (def.placeholder) {
      return { strategy: "placeholder" as LocatorStrategy, value: def.placeholder };
    }
    throw new Error("Screen element definition must have at least one locator property");
  }
}
