# Phase 4 — TypeScript SDK

**Timeline:** Weeks 9–10
**Status:** Not Started
**Platform:** macOS, Windows, Linux

## Objective

Build the developer-facing TypeScript SDK that communicates with the Rust engine. Provide a Playwright-inspired API for device interaction, locator declaration, screen registry, assertions, and Vitest integration. Prove cross-platform parity by running the same TypeScript test on both Android and iOS.

## Scope

- `@mobileflow/core` — device abstraction, locator API, element handles
- `@mobileflow/test` — Vitest integration, fixtures, assertions, test lifecycle
- `@mobileflow/config` — `defineConfig()`, `mobileflow.config.ts` schema
- Screen registry (`defineScreen`)
- Lazy locators (resolve on action, not on declaration)
- Automatic waiting (visible + enabled + stable before interaction)
- Cross-platform locator mapping (per-platform overrides)
- Custom assertion matchers

## Deliverables

### 1. `@mobileflow/core`

```
packages/core/
├── src/
│   ├── device.ts          # Device class — main interaction entry point
│   ├── element.ts         # ElementHandle — lazy, action-triggering
│   ├── locator.ts         # Locator builders (getByTestId, getByRole, etc.)
│   ├── screen.ts          # Screen registry (defineScreen)
│   ├── types.ts           # Shared types (DeviceInfo, ElementInfo, Bounds, etc.)
│   ├── errors.ts          # MobileFlowError hierarchy
│   ├── transport.ts       # IPC to Rust engine (stdin/stdout JSON-RPC or local socket)
│   ├── waiter.ts          # Auto-wait logic (poll until condition met)
│   └── index.ts           # Public API exports
```

**Device API:**
```typescript
export class Device {
  // Locator builders — return lazy Locator objects
  getByTestId(testId: string): Locator;
  getByRole(role: Role, options?: { name?: string }): Locator;
  getByText(text: string, options?: { exact?: boolean }): Locator;
  getByLabel(label: string): Locator;
  getByPlaceholder(placeholder: string): Locator;

  // Screen registry
  screen(name: string): ScreenHandle;
  defineScreen(name: string, elements: ScreenDefinition): Screen;

  // App lifecycle
  launch(appId?: string): Promise<void>;
  terminate(appId?: string): Promise<void>;

  // Direct actions
  screenshot(): Promise<Buffer>;
  back(): Promise<void>;
  swipe(direction: Direction): Promise<void>;

  // State
  info(): Promise<DeviceInfo>;
  hierarchy(): Promise<UiSnapshot>;
}
```

**Locator API (lazy — no network call until action):**
```typescript
export class Locator {
  // Actions (trigger resolution + auto-wait + execution)
  tap(): Promise<void>;
  fill(text: string): Promise<void>;
  clear(): Promise<void>;
  longPress(duration?: number): Promise<void>;
  swipe(direction: Direction): Promise<void>;

  // Assertions (trigger resolution + polling)
  // Used via expect(): expect(locator).toBeVisible()

  // Chaining
  filter(options: FilterOptions): Locator;
  nth(index: number): Locator;
  first(): Locator;
  last(): Locator;

  // Inspection (trigger resolution)
  textContent(): Promise<string>;
  isVisible(): Promise<boolean>;
  isEnabled(): Promise<boolean>;
  boundingBox(): Promise<Bounds>;
  screenshot(): Promise<Buffer>;
}
```

### 2. Screen Registry

```typescript
// Define once
const Login = device.defineScreen("Login", {
  username: { role: "textbox", name: "Username" },
  password: { role: "textbox", name: "Password" },
  submit:   { testId: "login.submit" },
});

// Use in tests
await Login.username.fill("john");
await Login.password.fill("secret");
await Login.submit.tap();
```

**Cross-platform mapping:**
```typescript
const Login = device.defineScreen("Login", {
  submit: {
    android: { testId: "login_submit_btn" },
    ios:     { testId: "loginSubmitButton" },
  },
});
```

### 3. `@mobileflow/test`

```
packages/test/
├── src/
│   ├── index.ts           # Re-exports test, expect, describe
│   ├── fixtures.ts        # Device fixture provider
│   ├── matchers.ts        # Custom Vitest matchers
│   ├── lifecycle.ts       # beforeAll/afterAll session management
│   ├── reporter.ts        # Vitest reporter plugin (screenshots on failure)
│   └── setup.ts           # Vitest setup file (register matchers)
```

**Test API:**
```typescript
import { test, expect } from "@mobileflow/test";

test("Login successfully", async ({ device }) => {
  await device.launch();
  await device.getByRole("textbox", { name: "Username" }).fill("john");
  await device.getByRole("textbox", { name: "Password" }).fill("secret");
  await device.getByRole("button", { name: "Login" }).tap();
  await expect(device.getByText("Welcome")).toBeVisible();
});
```

**Fixtures provided by `@mobileflow/test`:**
- `device` — connected device with app launched
- `config` — resolved MobileFlow configuration

**Custom assertion matchers:**
```typescript
await expect(locator).toBeVisible();
await expect(locator).toBeEnabled();
await expect(locator).toBeDisabled();
await expect(locator).toHaveText(expected);
await expect(locator).toHaveTextContaining(substring);
await expect(locator).toHaveValue(expected);
await expect(locator).toHaveCount(n);     // for multi-element locators
await expect(locator).not.toBeVisible();
```

Assertions poll with configurable timeout (default 5000ms).

### 4. `@mobileflow/config`

```typescript
import { defineConfig } from "@mobileflow/config";

export default defineConfig({
  project: "My App Tests",
  platforms: ["android", "ios"],

  timeout: 10000,
  expect: { timeout: 5000 },

  execution: {
    workers: 2,
    retries: 0,
    screenshot: "on-failure",  // "on-failure" | "always" | "off"
  },

  devices: {
    android: {
      appId: "com.example.app",
      appPath: "./app-debug.apk",    // optional
    },
    ios: {
      bundleId: "com.example.app",
      appPath: "./App.app",           // optional
      simulator: "iPhone 15",         // optional, default = first available
    },
  },
});
```

### 5. Auto-Wait Logic

Before every action, the SDK automatically:

1. **Resolve** — find the element via the locator
2. **Wait visible** — poll until `visible === true`
3. **Wait enabled** — poll until `enabled === true`
4. **Wait stable** — if bounds changed between two polls, wait for stability
5. **Execute** — perform the action
6. **Verify** — optionally check post-action state

```typescript
// Configurable per-action
await locator.tap({ timeout: 3000 });
await locator.fill("text", { timeout: 10000 });

// Configurable globally
defineConfig({ timeout: 15000 });
```

**Non-idempotent safety:** Actions like `tap` on payment buttons do NOT auto-retry after uncertain execution. Only locator resolution and pre-conditions retry.

### 6. TypeScript ↔ Rust Communication

**Transport:** Spawn the Rust engine as a child process. Communicate via stdin/stdout JSON lines (one JSON object per line).

```
TypeScript SDK
    │
    │ spawn("mobileflow", ["engine", "--stdio"])
    │ stdin: JSON command lines
    │ stdout: JSON response lines
    ▼
Rust Engine (child process)
    │
    │ TCP socket
    ▼
Native Adapter
```

**Why stdin/stdout over HTTP/gRPC:**
- No port conflicts
- No firewall issues on Windows
- Simple, debuggable
- Works identically on all platforms

## Implementation Details

### Vitest Integration

The `@mobileflow/test` package configures Vitest:
- Register custom matchers via `expect.extend()`
- Provide `device` fixture via `test.extend()`
- Auto-capture screenshots on test failure
- Generate test report data

### Error Messages

Follow Playwright's approach — errors should be actionable:
```
Error: locator.tap: element not found

  Locator: getByRole("button", { name: "Login" })
  Waiting for: visible and enabled
  Timeout: 5000ms

  Available elements matching role "button":
    - "Sign Up" (testId: signup-btn)
    - "Forgot Password" (testId: forgot-btn)

  Screenshot saved: test-results/login-test/failure-1.png
  UI hierarchy saved: test-results/login-test/hierarchy-1.json
```

## Exit Criteria

- [ ] `@mobileflow/core` exports Device, Locator, Screen APIs
- [ ] `@mobileflow/test` integrates with Vitest
- [ ] `@mobileflow/config` supports `defineConfig()`
- [ ] `device.getByTestId()`, `getByRole()`, `getByText()` return lazy locators
- [ ] `locator.tap()`, `locator.fill()` execute via Rust engine
- [ ] `expect(locator).toBeVisible()` polls with timeout
- [ ] Screen registry works with `defineScreen()`
- [ ] Auto-wait runs before every action
- [ ] Same TypeScript test passes on Android emulator AND iOS simulator
- [ ] SDK builds and types compile on macOS, Windows, Linux
- [ ] Error messages include locator, timeout, and suggestions

## Task Checklist

- [ ] Implement `@mobileflow/core` Device class
- [ ] Implement Locator class (lazy, chainable)
- [ ] Implement Screen registry
- [ ] Implement transport layer (stdin/stdout to Rust)
- [ ] Implement auto-wait logic
- [ ] Implement `@mobileflow/test` Vitest fixtures
- [ ] Implement custom assertion matchers
- [ ] Implement `@mobileflow/config` defineConfig
- [ ] Implement screenshot-on-failure reporter
- [ ] Implement actionable error messages
- [ ] Add Rust engine `--stdio` mode for SDK communication
- [ ] Write unit tests for locator building
- [ ] Write unit tests for auto-wait
- [ ] Write integration test: same test on Android + iOS
- [ ] Write example test project
- [ ] Document SDK API
