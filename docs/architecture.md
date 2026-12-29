# MobileFlow — Technical Architecture & Implementation Blueprint

> Architecture proposal — Android + iOS — Rust + TypeScript

I recommend treating this as a completely new mobile automation framework, not an Appium wrapper or a replacement WebDriver server.

The project should have its own execution engine, locator system, test API, device management, reporting and debugging experience.

**The guiding principle:**
Mobile automation should feel as simple as Playwright, execute as efficiently as possible through native mobile automation interfaces, and require significantly less configuration than traditional Appium projects.

I'll use **MobileFlow** as the working project name. We can rename it later.

---

## 1. Product Vision and Design Principles

Our goal is to create a framework that allows a developer to write:

```typescript
test("Customer login", async ({ device }) => {
    const login = device.screen("Login");

    await login.fill("Username", "john");
    await login.fill("Password", "secret");
    await login.tap("Login");

    await expect(device.screen("Dashboard"))
        .toBeVisible();
});
```

**Without requiring the developer to:**
- Install and configure an Appium server.
- Configure WebDriver capabilities.
- Manage XPath expressions.
- Add arbitrary sleeps.
- Manually manage device sessions.
- Write platform-specific test implementations.
- Build screenshot and reporting infrastructure separately.

### Our Seven Design Principles

| Principle | Design Decision |
|---|---|
| Lightweight | Rust execution engine |
| Cross-platform | Shared API, separate native adapters |
| Easy authoring | TypeScript SDK |
| Reliable | Automatic synchronisation and deterministic execution |
| Maintainable | Semantic locators and test IDs |
| Observable | Screenshots, logs, traces and reports |
| Extensible | Plugin-based platform adapters |

One important product decision: we should not promise zero installation requirements. Android still needs its platform tooling, while iOS requires macOS and Xcode. Instead, MobileFlow should automatically detect, validate and configure as much as possible.

---

## 2. Technical Architecture

I recommend a five-layer architecture.

```
Layer 1 – Developer Experience
  TypeScript SDK · Test API · Assertions · Fixtures

Layer 2 – Rust Automation Engine
  Execution · Locators · Waits · Sessions · Scheduling

Layer 3 – Native Adapter Interface
  Standardised commands and responses
  ┌─────────────────────┐  ┌─────────────────────┐
  │      Android         │  │        iOS           │
  │ Kotlin + UIAutomator │  │ Swift + XCTest/      │
  │                      │  │        XCUITest      │
  └─────────────────────┘  └─────────────────────┘

Layer 4 – Device Management
  ADB · Android Emulator · iOS Simulator · Physical devices

Layer 5 – Observability
  Screenshots · Logs · Traces · HTML reports
```

There is one architectural separation I consider particularly important:

> **The TypeScript SDK must never directly communicate with Android or iOS.**

It communicates with the Rust engine. The Rust engine communicates with the native adapters.

This gives us freedom to change the native implementation without breaking test scripts.

### 2.1 Layer 1 – TypeScript SDK

This is what automation engineers interact with.

**Recommended technology:**
- TypeScript
- Node.js
- npm distribution
- Playwright-inspired API design
- Native Rust engine communication

**Responsibilities:**
- Test definition.
- Test lifecycle.
- Fixtures.
- Assertions.
- Locator declarations.
- User-facing error messages.
- Test hooks.

We should support two execution styles:

```typescript
// Style A: Screen-oriented
await device.screen("Login").tap("Submit");

// Style B: Locator-oriented
await device.getByRole("button", {
    name: "Submit"
}).tap();
```

Both should be first-class APIs.

### 2.2 Layer 2 – Rust Automation Engine

This is the heart of MobileFlow.

**Recommended Rust crates:**

| Crate | Responsibility |
|---|---|
| Tokio | Asynchronous execution |
| Serde | Serialisation |
| Axum | Optional local control server |
| Tonic | Optional gRPC transport |
| Tracing | Structured logging |
| Thiserror | Error handling |
| Clap | CLI |
| UUID | Session identifiers |
| Notify | File watching |

I would start with Tokio, Serde, Clap and Tracing.

Do not introduce Axum or gRPC unless the architecture actually requires them.

**The engine should own:**
1. Device session management.
2. Command scheduling.
3. Locator resolution.
4. Automatic waiting.
5. Action execution.
6. Timeout handling.
7. Retry policies.
8. Screenshot capture.
9. Failure diagnostics.
10. Parallel device execution.

**Execution example**

A TypeScript command:

```typescript
await device.getByText("Login").tap();
```

Becomes a structured command:

```json
{
  "sessionId": "session-001",
  "command": "tap",
  "locator": {
    "strategy": "text",
    "value": "Login"
  },
  "timeout": 5000
}
```

Rust resolves the locator, obtains the native element reference and executes the interaction through the appropriate adapter.

This is much more maintainable than embedding platform-specific logic in the TypeScript SDK.

### 2.3 Layer 3 – Native Adapters

This is where Android and iOS differ.

#### Android Adapter (V1)

**Recommended:**
- Kotlin
- Android UIAutomator
- ADB
- Android accessibility/UI hierarchy APIs

**The Kotlin adapter handles:**
- Element discovery.
- Click and long-click.
- Text input.
- Swipe and scroll.
- Keyboard operations.
- Screenshots.
- Application launch and termination.

#### iOS Adapter (V1)

**Recommended:**
- Swift
- XCTest
- XCUITest
- Xcode command-line tooling

**The Swift adapter handles:**
- Accessibility hierarchy.
- Element discovery.
- Tap and text input.
- Scrolling.
- Keyboard operations.
- Screenshots.
- Application lifecycle.

I would not attempt to make Rust directly replace XCTest or UIAutomator.

Instead, build a lightweight native adapter that exposes a standard command protocol to the Rust engine.

For iOS, we should initially use XCTest/XCUITest rather than inventing a custom iOS automation mechanism. This also means accepting Apple's Xcode signing and execution requirements.

---

## 3. Layer 4 – Device Management

The device management layer should be completely independent of test authoring.

We need a standard interface:

```rust
pub trait DeviceAdapter {
    async fn connect(&self) -> Result<DeviceInfo>;
    async fn launch(&self, app_id: &str) -> Result<()>;
    async fn terminate(&self, app_id: &str) -> Result<()>;
    async fn get_hierarchy(&self) -> Result<UiSnapshot>;
    async fn tap(&self, element: ElementRef) -> Result<()>;
    async fn input_text(&self, text: &str) -> Result<()>;
    async fn swipe(&self, gesture: Gesture) -> Result<()>;
    async fn screenshot(&self) -> Result<Vec<u8>>;
}
```

> This is conceptual Rust code; the actual trait will need to account for asynchronous trait support and adapter lifecycle.

**The device manager should support:**

| Capability | Android | iOS |
|---|---|---|
| Device discovery | ADB | simctl / Xcode |
| App installation | ADB | simctl / Xcode |
| App launch | ADB | XCTest |
| Element discovery | UIAutomator | XCUITest |
| Screenshots | ADB | XCTest / simctl |
| Gestures | Native adapter | XCTest |
| Logs | Logcat | OS / test logs |
| Parallel devices | Yes | Yes |

### Important Implementation Detail

I recommend using a persistent native adapter session rather than starting a new native process for every tap or text input.

**The communication model should be:**

```
TypeScript SDK
      |
      v
Rust Engine
      |
      | Structured commands
      v
Native Adapter
      |
      | Native API
      v
Mobile Device
```

The Rust engine maintains a session, while the adapter handles commands and returns structured results.

For Android, investigate the modern UIAutomator 2.4 API. Google specifically recommends its newer predicate-based approach for new UI automation development, although the documented API is still under development.

For iOS, XCTest/XCUIAutomation is the native foundation. Apple provides UI element queries, element attributes and UI snapshots.

**Platform support commitment:**
- **MVP:** Android emulator, Android physical device, iOS simulator.
- **Next milestone:** iOS physical device.
- **Later:** Device farms and cloud execution.

We should design for both platforms from day one, but not make physical iOS device support a blocker for the first working release. Physical iOS execution requires additional Xcode signing, provisioning and device connectivity work.

---

## 4. Locator Engine – Our Biggest Differentiator

This deserves its own Rust module.

I don't want MobileFlow to become another framework where developers spend 60% of their time maintaining XPath.

### 4.1 Locator Resolution Priority

| Priority | Strategy | Rationale |
|---|---|---|
| 1 | Accessibility ID / Test ID | Most reliable |
| 2 | Accessibility label | Semantic identification |
| 3 | Role + accessible name | Button, textbox, switch |
| 4 | Visible text | User-visible content |
| 5 | Placeholder / hint | Form identification |
| 6 | Scoped screen locator | Container-based search |
| 7 | Native selector | Advanced fallback |
| 8 | XPath | Last resort |

We must not blindly try every locator strategy until something matches. This could accidentally click the wrong element.

**Instead:**
1. Resolve the locator using the declared strategy.
2. Check the number of matches.
3. Check visibility and interactability.
4. Fail with an informative error if ambiguous.
5. Suggest alternative locators if necessary.

### 4.2 Semantic Locator API

```typescript
// Accessibility identifier
device.getByTestId("login-button");

// Accessible role
device.getByRole("button", {
    name: "Login"
});

// Visible text
device.getByText("Welcome back");

// Label
device.getByLabel("Email address");

// Placeholder
device.getByPlaceholder("Enter email");

// Screen-scoped locator
device.screen("Login")
    .getByRole("button", { name: "Login" });
```

These should be **lazy locators**: finding an element should happen when an action or assertion runs, not when the locator is initially declared.

### 4.3 Logical Screens

I want to introduce a concept called **Screen Registry**.

**Example:**

```typescript
const Login = device.defineScreen("Login", {
    username: {
        role: "textbox",
        name: "Username"
    },

    password: {
        role: "textbox",
        name: "Password"
    },

    submit: {
        testId: "login.submit"
    }
});
```

Then:

```typescript
await Login.username.fill("john");
await Login.password.fill("secret");
await Login.submit.tap();
```

The screen registry is a developer-defined abstraction, not an AI guessing which screen is currently displayed.

This distinction is important for reliable automation.

### 4.4 Cross-Platform Locator Mapping

A single test should work on both platforms:

```typescript
const Login = device.defineScreen("Login", {
    submit: {
        android: {
            testId: "login_submit"
        },
        ios: {
            testId: "login_submit"
        }
    }
});
```

If the application has different accessibility identifiers on each platform, developers can map them separately.

Ideally, applications should expose consistent accessibility identifiers across Android and iOS.

---

## 5. Automatic Waiting and Execution Reliability

This is another area where I would borrow heavily from Playwright.

Playwright checks whether an element is uniquely resolved, visible, stable, enabled and able to receive events before interacting with it.

MobileFlow should introduce its own equivalent.

### Example

```typescript
await device.getByRole("button", {
    name: "Submit"
}).tap();
```

**Before tapping:**
1. Resolve the element.
2. Wait for it to appear.
3. Ensure it is visible.
4. Ensure it is enabled.
5. Check that it is not moving, where the platform exposes sufficient information.
6. Perform the tap.
7. Verify the interaction result if requested.

### Waiting Configuration

```toml
[timeouts]
default = 10000
action = 5000
navigation = 15000
assertion = 5000

[execution]
retry_failed_action = false
auto_wait = true
```

I would make automatic waiting enabled by default.

However, we should be careful with automatic retries.

For example, if a payment button is tapped and the response times out, tapping it again could submit a second payment.

**Therefore:**
- Locator resolution can retry.
- Visibility checks can retry.
- Assertions can retry.
- **Non-idempotent actions should not automatically retry after an uncertain execution result.**

That distinction is essential for production-grade automation.

---

## 6. Test Runner and TypeScript SDK Design

I recommend using **Vitest** initially instead of immediately building our own complete test runner.

**Why?** We can focus on the mobile automation engine instead of spending months implementing test discovery, hooks, filtering, test lifecycle and reporting.

**Our package structure could look like this:**

```
@mobileflow/core
@mobileflow/android
@mobileflow/ios
@mobileflow/test
@mobileflow/cli
@mobileflow/inspector
```

The `@mobileflow/test` package wraps Vitest and provides device fixtures and lifecycle management.

### Example Test

```typescript
import { test, expect } from "@mobileflow/test";

test("Login successfully", async ({ device }) => {

    await device.launch();

    const login = device.screen("Login");

    await login.get("username").fill("john");
    await login.get("password").fill("secret");
    await login.get("submit").tap();

    await expect(
        device.getByText("Welcome")
    ).toBeVisible();

});
```

### More Advanced Example

```typescript
test.describe("Account management", () => {

    test.beforeEach(async ({ device }) => {
        await device.launch();
    });

    test("Update profile", async ({ device }) => {

        await device.getByRole("button", {
            name: "Profile"
        }).tap();

        await device.getByLabel("Display name")
            .fill("John Tan");

        await device.getByRole("button", {
            name: "Save"
        }).tap();

        await expect(
            device.getByText("Profile updated")
        ).toBeVisible();

    });

});
```

**The API should support:**
- `test()`
- `test.describe()`
- `test.beforeEach()`
- `test.afterEach()`
- `test.skip()`
- `expect()`
- Device fixtures.
- Per-test timeout.
- Retry configuration.
- Parallel test execution.

Vitest is an implementation choice, not a permanent dependency of the engine. We should keep the core independent so that we can build a dedicated runner later.

---

## 7. Inspector and Developer Experience

I consider the inspector a first-class product feature, not something we should postpone indefinitely.

**The intended experience:**

```bash
mobileflow inspect
```

**The inspector should display:**

| Panel | Information |
|---|---|
| Device | Device name, OS and resolution |
| Screenshot | Live device screenshot |
| Element tree | Current UI hierarchy |
| Properties | Text, label, ID, role, bounds |
| Selector | Generated MobileFlow locator |
| Actions | Tap, fill, swipe and scroll |

When the user selects an element, we generate:

```typescript
await device.getByTestId("login.submit").tap();
```

If there is no accessibility identifier:

```typescript
await device.getByRole("button", {
    name: "Login"
}).tap();
```

If neither is reliable, the inspector should explain why and offer alternatives.

**Future feature:** A recording mode that turns manual interactions into editable TypeScript test code.

---

## 8. Project Repository Structure

I recommend a Rust workspace combined with a TypeScript monorepo.

```
mobileflow/
│
├── Cargo.toml
├── package.json
├── pnpm-workspace.yaml
├── README.md
├── LICENSE
│
├── crates/
│   ├── mobileflow-core/
│   │   └── src/
│   │       ├── device.rs
│   │       ├── element.rs
│   │       ├── locator.rs
│   │       ├── snapshot.rs
│   │       ├── command.rs
│   │       └── error.rs
│   │
│   ├── mobileflow-engine/
│   │   └── src/
│   │       ├── executor.rs
│   │       ├── session.rs
│   │       ├── scheduler.rs
│   │       ├── wait.rs
│   │       └── retry.rs
│   │
│   ├── mobileflow-locator/
│   ├── mobileflow-device/
│   ├── mobileflow-android/
│   ├── mobileflow-ios/
│   ├── mobileflow-protocol/
│   ├── mobileflow-inspector/
│   ├── mobileflow-reporter/
│   └── mobileflow-cli/
│
├── adapters/
│   ├── android/
│   │   ├── build.gradle.kts
│   │   └── src/
│   │
│   └── ios/
│       ├── Package.swift
│       └── Sources/
│
├── packages/
│   ├── sdk/
│   ├── test/
│   ├── assertions/
│   └── config/
│
├── examples/
│   ├── android-demo/
│   ├── ios-demo/
│   └── cross-platform-demo/
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── android/
│   └── ios/
│
├── benchmarks/
│
├── docs/
│
└── scripts/
```

**Why separate the adapters?**

Imagine we eventually want to support:
- Android.
- iOS.
- HarmonyOS, subject to supported automation interfaces.
- Cloud device providers.
- Custom enterprise device infrastructure.

We shouldn't have to rewrite the Rust execution engine to support another platform.

We should only need to implement the adapter interface and its capabilities.

### 8.1 Native Adapter Communication Protocol

I recommend defining a versioned JSON protocol initially.

**Example request:**

```json
{
  "protocolVersion": "1",
  "sessionId": "abc123",
  "requestId": "req001",
  "command": "findElement",
  "payload": {
    "strategy": "accessibilityId",
    "value": "login.submit"
  }
}
```

**Example response:**

```json
{
  "protocolVersion": "1",
  "requestId": "req001",
  "success": true,
  "data": {
    "elementId": "element-123",
    "visible": true,
    "enabled": true
  }
}
```

**The protocol should define:**
- Request and response schemas.
- Protocol versioning.
- Error codes.
- Session lifecycle.
- Element reference lifecycle.
- Command timeouts.
- Cancellation.
- Screenshot transfer.
- Native capability discovery.

**Transport recommendations:**

| Environment | Initial Transport |
|---|---|
| Rust ↔ Android adapter | ADB-forwarded local socket |
| Rust ↔ iOS simulator adapter | Local TCP socket |
| Rust ↔ physical iOS adapter | Xcode-managed test runner with a dedicated transport bridge |
| TypeScript ↔ Rust | Local process IPC |

JSON is preferable for the first implementation because it is easy to debug. We can benchmark MessagePack or another binary format later.

One important consideration: the native adapters must run in a persistent session. We should avoid repeatedly launching instrumentation or XCTest for every individual command.

---

## 9. Configuration and Installation Experience

This is one of the most important parts of the product.

Our framework should be much easier to bootstrap than a conventional Appium installation.

### Desired Developer Experience

```bash
# Install
npm install -g @mobileflow/cli

# Create project
mobileflow init my-tests

# Check environment
mobileflow doctor

# Find connected devices
mobileflow devices

# Run tests
mobileflow test
```

**The CLI should automatically detect:**

**Android:**
- ADB availability.
- Android SDK.
- Connected emulator/device.
- Device authorisation.
- Required adapter version.

**iOS:**
- macOS availability.
- Xcode installation.
- Xcode command-line tools.
- Available simulators.
- Device pairing and signing requirements.

### Example Configuration

`mobileflow.config.ts`

```typescript
import { defineConfig } from "@mobileflow/test";

export default defineConfig({

    project: "MobileFlow Demo",

    platforms: ["android", "ios"],

    timeout: 10000,

    expect: {
        timeout: 5000
    },

    execution: {
        workers: 2,
        retries: 0,
        screenshot: "on-failure",
        video: "off"
    },

    devices: {
        android: {
            appId: "com.example.app"
        },

        ios: {
            bundleId: "com.example.app"
        }
    }

});
```

I would also include a `mobileflow doctor --fix` command eventually.

It should explain exactly what is missing and offer safe, explicit fixes rather than silently modifying the user's environment.

---

## 10. MVP Scope – What We Should Actually Build

I would resist the temptation to build all the features at once.

Our first release should prove three things:
1. A developer can start quickly.
2. The same TypeScript test can execute on Android and iOS.
3. The engine is measurably more efficient than our chosen baselines.

### MobileFlow MVP 0.1 — Core Scope

- [ ] Rust CLI — Project creation, device discovery and environment checks
- [ ] Rust engine — Sessions, commands, lifecycle and error handling
- [ ] Android adapter — Launch, inspect, tap, fill, swipe and screenshot
- [ ] iOS adapter — Simulator launch, inspect, tap, fill, swipe and screenshot
- [ ] TypeScript SDK — Locator API and device abstraction
- [ ] Test integration — Vitest integration and assertions
- [ ] Automatic waits — Visibility, enabled state and assertion polling
- [ ] Diagnostics — Screenshots, UI hierarchy and logs on failure
- [ ] Documentation — Installation and working sample projects

### Features Deliberately Excluded from MVP

| Feature | Why Postpone It |
|---|---|
| AI test generation | Need stable locator and execution engine first |
| Self-healing | Could cause incorrect interactions |
| Visual AI recognition | Additional complexity and false positives |
| Cloud device farm | Infrastructure cost |
| Video recording | Not essential to prove core architecture |
| GUI test builder | Requires a mature inspector |
| Full accessibility auditing | Separate product capability |
| WebView automation | Requires another automation strategy |

For WebViews, we should eventually provide a dedicated context abstraction. Native UI automation and web DOM automation are different capabilities.

---

## 11. Implementation Roadmap

I would organise the project into six milestones.

> Estimated schedule for a focused solo developer; actual timing depends heavily on native adapter integration and debugging.

### Milestone 1 – Architecture Foundation (Weeks 1–2)

**Deliverables:**
- Git repository.
- Rust workspace.
- TypeScript workspace.
- JSON protocol specification.
- CLI skeleton.
- Device adapter interface.
- Initial CI pipeline.

**Exit criterion:** Rust CLI can communicate with a mock native adapter.

### Milestone 2 – Android Engine (Weeks 3–5)

**Deliverables:**
- Android native adapter.
- Device discovery.
- Application launch.
- UI hierarchy retrieval.
- Locator resolution.
- Tap, fill, swipe.
- Screenshots.

**Exit criterion:** Complete a login journey on an Android emulator.

### Milestone 3 – iOS Engine (Weeks 6–8)

**Deliverables:**
- XCTest/XCUITest integration.
- Simulator management.
- Native adapter protocol.
- Element discovery.
- Interaction commands.
- Screenshots and logs.

**Exit criterion:** Complete the same login journey on an iOS simulator.

### Milestone 4 – TypeScript API (Weeks 9–10)

**Deliverables:**
- SDK.
- Locator API.
- Screen registry.
- Vitest integration.
- Assertions.
- Fixtures.
- Automatic waits.

**Exit criterion:** Same TypeScript test executes on both platforms.

### Milestone 5 – Reliability and Reporting (Weeks 11–12)

**Deliverables:**
- Failure diagnostics.
- HTML report.
- Timeout management.
- Session recovery.
- Parallel device execution.
- Performance benchmarks.

**Exit criterion:** Repeated test runs produce consistent results and useful diagnostics.

### Milestone 6 – Developer Experience (Weeks 13–16)

**Deliverables:**
- Interactive inspector.
- Project scaffolding.
- Setup diagnostics.
- Documentation.
- Example projects.
- Initial release packaging.

**Exit criterion:** A new developer can create and execute a test without manually configuring native automation infrastructure.

---

## 12. Performance Benchmarking Strategy

We must establish a baseline before making performance claims.

**I recommend benchmarking three frameworks:**

| Framework | Role |
|---|---|
| Appium | Traditional baseline |
| Maestro | Lightweight baseline |
| MobileFlow | Our implementation |

Use identical devices, app builds, test data and test journeys.

### Benchmark Scenarios

| Scenario | Measurement |
|---|---|
| Framework startup | Time to ready |
| Device discovery | Time to detect device |
| Application launch | Time until ready |
| Element discovery | Locator resolution latency |
| Tap operation | Command round-trip latency |
| Text input | Completion latency |
| Full login | End-to-end execution time |
| 100 repeated runs | Success rate |
| Parallel execution | Throughput and resource usage |

### Proposed Initial Engineering Targets

> These are targets, not measured results.

| Metric | Initial Target |
|---|---|
| Rust engine idle memory | Below 50 MB |
| Locator resolution overhead | Under 200 ms for a simple local query |
| Command transport overhead | Under 50 ms on a local connection |
| Framework startup | Under 2 seconds, excluding native adapter startup |
| Test reliability | At least 99% on a stable test application |

We should report both framework overhead and total device operation time.

For example, if Android takes 500 ms to perform an interaction, we should not claim the Rust engine takes 500 ms. We need to isolate the time spent in the engine, transport, adapter and operating system.

Also, Maestro is an important benchmark because it already provides lightweight automation, automatic waits and a relatively simple setup experience. We need to outperform an actual alternative, not just an older Appium configuration.

---

## 13. Technical Risks and Decisions We Must Address

There are several things I would resolve before committing to the implementation.

| Risk | Mitigation |
|---|---|
| Android API changes | Isolate UIAutomator implementation behind adapter |
| iOS Xcode dependency | Keep all Apple-specific logic inside Swift adapter |
| Element ID becomes stale | Refresh native snapshots and resolve elements again |
| Different accessibility behaviour | Normalise native properties into a common element model |
| Flaky animations | Stability checks and condition-based waiting |
| Duplicate actions | Never blindly retry uncertain non-idempotent commands |
| Parallel execution conflicts | One isolated session per device |
| Native adapter crashes | Session health checks and diagnostic recovery |

### Three Architectural Decisions I Particularly Recommend

**A.** Do not implement AI-based locator matching in the core engine.

Keep the core deterministic. AI can suggest selectors, but it should never silently change a test's intended target.

**B.** Don't introduce an Appium compatibility layer in V1.

That would create unnecessary complexity and force us to maintain legacy behaviour.

**C.** Keep the native adapter protocol independent of Rust.

The protocol should be documented and versioned. Eventually, third-party developers could create their own adapters.

---

## 14. Technology Stack – Final Recommendation

This is the stack I would commit to initially.

| Area | Technology | Decision |
|---|---|---|
| Core engine | Rust | Selected |
| Async runtime | Tokio | Selected |
| Android | Kotlin + UIAutomator | Selected |
| iOS | Swift + XCTest/XCUITest | Selected |
| Test API | TypeScript | Selected |
| Test runner | Vitest | Selected |
| Package manager | pnpm | Recommended |
| Rust package manager | Cargo | Selected |
| Protocol | Versioned JSON | Recommended |
| CLI | Clap | Selected |
| Logging | Tracing | Selected |
| Documentation | Markdown + documentation website | Later |
| CI/CD | GitHub Actions | Recommended |

**Useful official references:**
- [Rust Documentation](https://doc.rust-lang.org/)
- [Android UIAutomator Documentation](https://developer.android.com/training/testing/other-components/ui-automator)
- [Apple XCTest Documentation](https://developer.apple.com/documentation/xctest)
- [Playwright Auto-waiting Reference](https://playwright.dev/docs/actionability)
- [Vitest Documentation](https://vitest.dev/)
- [Tokio Documentation](https://tokio.rs/)

---

## 15. What I Would Do First: A Technical Proof of Concept

Before implementing all six milestones, I would run a two-week technical spike.

This is important because the hardest part isn't Rust or TypeScript. It is making the native Android and iOS automation interfaces work reliably behind one protocol.

### Proof of Concept Acceptance Criteria

- [ ] Rust CLI discovers Android emulator.
- [ ] Rust CLI discovers iOS simulator.
- [ ] Android adapter returns UI hierarchy.
- [ ] iOS adapter returns UI hierarchy.
- [ ] Rust resolves an accessibility identifier.
- [ ] Rust can tap an element on both platforms.
- [ ] Rust can enter text on both platforms.
- [ ] Rust captures screenshots on both platforms.
- [ ] One command protocol works for both adapters.
- [ ] No Appium server is running.

I would explicitly test the native execution lifecycle before settling on the persistent socket design. Android instrumentation and XCTest have different lifecycle constraints. The protocol must accommodate both rather than forcing them into an unsuitable process model.

For Android, also investigate whether the modern UIAutomator API is sufficiently stable for our initial release; keep its implementation replaceable.

---

## 16. The Long-Term Opportunity

I see three potential product layers:

### MobileFlow Core (Open Source)
- Rust engine.
- Native adapters.
- TypeScript SDK.
- CLI.
- Test execution.

### MobileFlow Studio (Future)
- Visual inspector.
- Test recorder.
- Selector generator.
- Test debugging.
- Execution dashboard.

### MobileFlow Cloud (Future Commercial)
- Hosted Android and iOS devices.
- Parallel test execution.
- Device allocation.
- Historical reports.
- Team collaboration.

This creates a potential path from an open-source developer tool to a commercial automation platform.

---

## Final Architectural Recommendation

### Core Architecture
- **Rust** = execution engine.
- **Kotlin** = Android adapter.
- **Swift** = iOS adapter.
- **TypeScript** = automation API.
- **Vitest** = initial test runner.
- **Native accessibility interfaces** = element discovery.

### Product Differentiation
- No Appium server.
- No mandatory Gherkin.
- No XPath-first automation.
- Automatic synchronisation.
- One API across Android and iOS.
- Integrated inspection and diagnostics.

---

> **My strongest recommendation is to build the Rust engine and native adapters before building the TypeScript SDK.**
>
> If we can prove that Rust can reliably control both Android and iOS through native adapters, the rest becomes a much more manageable software engineering project.
>
> The first deliverable should be a working Android and iOS login automation demonstration, using exactly the same TypeScript test.
>
> That will be our architectural proof that MobileFlow is genuinely cross-platform rather than simply two unrelated automation implementations hidden behind one API.
