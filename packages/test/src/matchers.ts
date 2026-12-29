import { expect } from "vitest";
import type { Locator } from "@nexma/core";

const DEFAULT_POLL_INTERVAL = 250;

async function poll<T>(
  fn: () => Promise<T>,
  check: (val: T) => boolean,
  timeoutMs: number,
): Promise<T> {
  const deadline = Date.now() + timeoutMs;
  let lastValue: T | undefined;
  let lastError: Error | undefined;

  while (Date.now() < deadline) {
    try {
      lastValue = await fn();
      if (check(lastValue)) return lastValue;
    } catch (err) {
      lastError = err instanceof Error ? err : new Error(String(err));
    }
    await new Promise((r) => setTimeout(r, DEFAULT_POLL_INTERVAL));
  }

  if (lastError) throw lastError;
  return lastValue as T;
}

function isLocator(value: unknown): value is Locator {
  return (
    value !== null &&
    typeof value === "object" &&
    "isVisible" in value &&
    "isEnabled" in value &&
    "getText" in value &&
    typeof (value as Locator).isVisible === "function"
  );
}

export function registerMatchers(assertionTimeout: number): void {
  expect.extend({
    async toBeVisible(received: unknown) {
      const locator = received as Locator;
      if (!isLocator(locator)) {
        return {
          pass: false,
          message: () => "Expected a Locator instance",
        };
      }

      try {
        const result = await poll(
          () => locator.isVisible(),
          (v) => v === true,
          assertionTimeout,
        );
        return {
          pass: result,
          message: () =>
            result
              ? "Expected element NOT to be visible, but it was"
              : "Expected element to be visible, but it was not",
        };
      } catch (err) {
        return {
          pass: false,
          message: () =>
            `Expected element to be visible, but got error: ${(err as Error).message}`,
        };
      }
    },

    async toBeHidden(received: unknown) {
      const locator = received as Locator;
      if (!isLocator(locator)) {
        return { pass: false, message: () => "Expected a Locator instance" };
      }

      try {
        const result = await poll(
          () => locator.isVisible(),
          (v) => v === false,
          assertionTimeout,
        );
        return {
          pass: !result,
          message: () =>
            !result
              ? "Expected element NOT to be hidden, but it was hidden"
              : "Expected element to be hidden, but it was visible",
        };
      } catch (err) {
        return {
          pass: false,
          message: () =>
            `Expected element to be hidden, but got error: ${(err as Error).message}`,
        };
      }
    },

    async toBeEnabled(received: unknown) {
      const locator = received as Locator;
      if (!isLocator(locator)) {
        return { pass: false, message: () => "Expected a Locator instance" };
      }

      try {
        const result = await poll(
          () => locator.isEnabled(),
          (v) => v === true,
          assertionTimeout,
        );
        return {
          pass: result,
          message: () =>
            result
              ? "Expected element NOT to be enabled, but it was"
              : "Expected element to be enabled, but it was disabled",
        };
      } catch (err) {
        return {
          pass: false,
          message: () =>
            `Expected element to be enabled, but got error: ${(err as Error).message}`,
        };
      }
    },

    async toBeDisabled(received: unknown) {
      const locator = received as Locator;
      if (!isLocator(locator)) {
        return { pass: false, message: () => "Expected a Locator instance" };
      }

      try {
        const result = await poll(
          () => locator.isEnabled(),
          (v) => v === false,
          assertionTimeout,
        );
        return {
          pass: !result,
          message: () =>
            !result
              ? "Expected element NOT to be disabled, but it was disabled"
              : "Expected element to be disabled, but it was enabled",
        };
      } catch (err) {
        return {
          pass: false,
          message: () =>
            `Expected element to be disabled, but got error: ${(err as Error).message}`,
        };
      }
    },

    async toHaveText(received: unknown, expected: string | RegExp) {
      const locator = received as Locator;
      if (!isLocator(locator)) {
        return { pass: false, message: () => "Expected a Locator instance" };
      }

      try {
        const text = await poll(
          () => locator.getText(),
          (t) =>
            t != null && (expected instanceof RegExp ? expected.test(t) : t === expected),
          assertionTimeout,
        );
        const pass =
          text != null && (expected instanceof RegExp ? expected.test(text) : text === expected);
        return {
          pass,
          message: () =>
            pass
              ? `Expected text NOT to match ${expected}, but got "${text}"`
              : `Expected text ${expected instanceof RegExp ? `matching ${expected}` : `"${expected}"`}, but got "${text}"`,
        };
      } catch (err) {
        return {
          pass: false,
          message: () =>
            `Expected element to have text ${expected}, but got error: ${(err as Error).message}`,
        };
      }
    },

    async toContainText(received: unknown, expected: string) {
      const locator = received as Locator;
      if (!isLocator(locator)) {
        return { pass: false, message: () => "Expected a Locator instance" };
      }

      try {
        const text = await poll(
          () => locator.getText(),
          (t) => t != null && t.includes(expected),
          assertionTimeout,
        );
        const pass = text != null && text.includes(expected);
        return {
          pass,
          message: () =>
            pass
              ? `Expected text NOT to contain "${expected}", but got "${text}"`
              : `Expected text containing "${expected}", but got "${text}"`,
        };
      } catch (err) {
        return {
          pass: false,
          message: () =>
            `Expected element to contain text "${expected}", but got error: ${(err as Error).message}`,
        };
      }
    },
  });
}

declare module "vitest" {
  interface Assertion<T> {
    toBeVisible(): Promise<void>;
    toBeHidden(): Promise<void>;
    toBeEnabled(): Promise<void>;
    toBeDisabled(): Promise<void>;
    toHaveText(expected: string | RegExp): Promise<void>;
    toContainText(expected: string): Promise<void>;
  }

  interface AsymmetricMatchersContaining {
    toBeVisible(): void;
    toBeHidden(): void;
    toBeEnabled(): void;
    toBeDisabled(): void;
    toHaveText(expected: string | RegExp): void;
    toContainText(expected: string): void;
  }
}
