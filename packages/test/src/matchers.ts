import type { Locator } from "@mobileflow/core";

export interface MobileFlowMatchers {
  toBeVisible(): Promise<void>;
  toBeHidden(): Promise<void>;
  toBeEnabled(): Promise<void>;
  toBeDisabled(): Promise<void>;
  toHaveText(expected: string | RegExp): Promise<void>;
  toContainText(expected: string): Promise<void>;
}

export function createMatchers() {
  return {
    async toBeVisible(locator: Locator) {
      const visible = await locator.isVisible();
      if (!visible) {
        throw new Error("Expected element to be visible, but it was not");
      }
    },

    async toBeHidden(locator: Locator) {
      const visible = await locator.isVisible();
      if (visible) {
        throw new Error("Expected element to be hidden, but it was visible");
      }
    },

    async toBeEnabled(locator: Locator) {
      const enabled = await locator.isEnabled();
      if (!enabled) {
        throw new Error("Expected element to be enabled, but it was disabled");
      }
    },

    async toBeDisabled(locator: Locator) {
      const enabled = await locator.isEnabled();
      if (enabled) {
        throw new Error("Expected element to be disabled, but it was enabled");
      }
    },

    async toHaveText(locator: Locator, expected: string | RegExp) {
      const text = await locator.getText();
      if (expected instanceof RegExp) {
        if (!expected.test(text)) {
          throw new Error(
            `Expected text matching ${expected}, but got "${text}"`,
          );
        }
      } else if (text !== expected) {
        throw new Error(`Expected text "${expected}", but got "${text}"`);
      }
    },

    async toContainText(locator: Locator, expected: string) {
      const text = await locator.getText();
      if (!text.includes(expected)) {
        throw new Error(
          `Expected text containing "${expected}", but got "${text}"`,
        );
      }
    },
  };
}
