# Phase 3 — iOS Engine

**Timeline:** Weeks 6–8
**Status:** Not Started
**Platform:** macOS only (Apple restriction)

## Objective

Build a Swift native adapter using XCTest/XCUITest that communicates with the Rust engine over a local TCP socket. Prove cross-platform parity by completing the same login journey that passed on Android, now on an iOS simulator.

## Scope

- Swift XCTest adapter package
- Simulator management via `simctl`
- UI hierarchy retrieval via XCUITest accessibility tree
- Same locator strategies as Android adapter
- Actions: tap, fill, swipe, screenshot
- Persistent XCTest runner session
- Rust `mobileflow-ios` crate for simulator/device orchestration
- Conditional compilation: compiles on all OSes, runs only on macOS

## Deliverables

### 1. Swift Native Adapter

```
adapters/ios/
├── Package.swift
├── Sources/
│   └── MobileFlowAdapter/
│       ├── AdapterServer.swift      # TCP listener inside XCTest runner
│       ├── CommandHandler.swift     # Protocol command dispatch
│       ├── ElementFinder.swift      # XCUIElement queries
│       ├── ActionExecutor.swift     # tap, fill, swipe, screenshot
│       ├── HierarchyBuilder.swift   # XCUIElement tree → JSON
│       └── Protocol.swift           # JSON request/response models
├── Tests/
│   └── MobileFlowAdapterTests/
│       └── AdapterTest.swift        # XCTest entry point that starts the adapter server
```

**Adapter lifecycle:**
1. Rust launches the XCTest bundle via `xcodebuild test-without-building` or `simctl`
2. The XCTest test case starts a TCP server on a known port
3. Rust connects to the socket
4. Commands flow over the persistent connection
5. Session ends when the XCTest process exits or is explicitly terminated

**Key difference from Android:** XCTest requires a host test bundle linked against the target app. The adapter is an XCTest test bundle that opens a socket instead of running assertions.

### 2. Rust `mobileflow-ios` Crate

```
crates/mobileflow-ios/
├── src/
│   ├── simctl.rs        # simctl wrapper (list, boot, install, launch, screenshot)
│   ├── xcodebuild.rs    # Build/run XCTest adapter
│   ├── discovery.rs     # Discover simulators and devices
│   ├── adapter.rs       # IosAdapter implementing DeviceAdapter trait
│   ├── session.rs       # Manage XCTest process lifecycle
│   └── lib.rs
```

**Conditional compilation:**
```rust
// All public functions exist on every platform.
// On non-macOS, they return PlatformNotSupported.

#[cfg(target_os = "macos")]
mod simctl_impl;

#[cfg(not(target_os = "macos"))]
mod simctl_stub;
```

This means `cargo build` and `cargo test` succeed on Windows/Linux (the crate compiles, functions return errors).

### 3. simctl Abstraction

```rust
pub struct Simctl;

impl Simctl {
    pub async fn list_devices() -> Result<Vec<SimDevice>>;
    pub async fn boot(udid: &str) -> Result<()>;
    pub async fn shutdown(udid: &str) -> Result<()>;
    pub async fn install(udid: &str, app_path: &Path) -> Result<()>;
    pub async fn launch(udid: &str, bundle_id: &str) -> Result<()>;
    pub async fn terminate(udid: &str, bundle_id: &str) -> Result<()>;
    pub async fn screenshot(udid: &str) -> Result<Vec<u8>>;
    pub async fn list_runtimes() -> Result<Vec<SimRuntime>>;
}
```

### 4. Element Model Mapping

Map iOS accessibility properties to MobileFlow's common element model:

| iOS Property | MobileFlow Property |
|-------------|-------------------|
| `identifier` (accessibility identifier) | `testId` |
| `label` (accessibility label) | `accessibilityLabel` |
| `elementType` | `role` (mapped: `.button` → `button`, `.textField` → `textbox`) |
| `value` | `text` |
| `placeholderValue` | `placeholder` |
| `isEnabled` | `enabled` |
| `exists` + `isHittable` | `visible` |
| `frame` | `bounds` |

### 5. Locator Resolution

Same priority pipeline as Android, iOS-specific implementation:

| Priority | Strategy | iOS Implementation |
|----------|----------|-------------------|
| 1 | `testId` | `app.descendants(matching: .any)["value"]` (accessibility identifier) |
| 2 | `accessibilityLabel` | `element.label == value` |
| 3 | `role` + `name` | `app.buttons["name"]`, `app.textFields["name"]`, etc. |
| 4 | `text` | `element.label == value` or `element.value == value` |
| 5 | `placeholder` | `element.placeholderValue == value` |

### 6. Actions

| Action | Implementation |
|--------|---------------|
| `tap` | `XCUIElement.tap()` |
| `longPress` | `XCUIElement.press(forDuration:)` |
| `fill` | Clear existing text + `XCUIElement.typeText(text)` |
| `clearText` | Select all + delete |
| `swipe` | `XCUIElement.swipeUp/Down/Left/Right()` or coordinate-based |
| `screenshot` | `XCUIScreen.main.screenshot()` → PNG data |
| `getHierarchy` | Walk `XCUIApplication.descendants(matching: .any)` → build tree |

## Implementation Details

### Adapter Communication Flow

```
Rust Engine
    │
    │ TCP (localhost)
    │ JSON protocol v1 (same as Android)
    ▼
Swift Adapter (running inside XCTest on simulator)
    │
    │ XCUITest API
    ▼
iOS Simulator
```

### XCTest Adapter Bundle Strategy

The adapter is an XCTest test that:
1. Starts a TCP server on a known port
2. Signals readiness (Rust polls or watches stdout)
3. Enters a run loop processing commands
4. Exits when the session closes

**Build approach:**
- Ship a pre-built XCTest runner (`.xctestrun` file) if possible
- Otherwise, require the user to have Xcode and build on first run
- `mobileflow doctor` checks Xcode version and command-line tools

### Physical Device Considerations (Post-MVP)

Physical iOS devices require:
- Valid Apple Developer signing identity
- Provisioning profile for the adapter bundle
- Device pairing via Xcode
- `devicectl` or Xcode-managed connectivity

**MVP scope:** Simulator only. Physical device support is a documented follow-up.

### `mobileflow doctor` Checks (iOS)

- [ ] Running on macOS
- [ ] Xcode installed (and minimum version)
- [ ] `xcode-select` command-line tools installed
- [ ] `simctl` available
- [ ] At least one iOS simulator runtime installed
- [ ] At least one simulator device available

On non-macOS:
```
iOS support requires macOS. Android is fully supported on this platform.
For iOS testing, use a macOS machine or macOS CI runner.
```

## Exit Criteria

- [ ] `mobileflow devices` lists iOS simulators (on macOS)
- [ ] `mobileflow doctor` validates iOS environment (on macOS)
- [ ] `mobileflow doctor` shows clear message on Windows/Linux
- [ ] Swift adapter builds and runs in simulator
- [ ] Persistent session established over local TCP socket
- [ ] `findElement` resolves accessibility ID, text, and role locators
- [ ] `tap`, `inputText`, `swipe`, `screenshot` all work
- [ ] `getHierarchy` returns a parseable element tree
- [ ] Same login journey that passed on Android now passes on iOS simulator
- [ ] `mobileflow-ios` crate compiles on macOS, Windows, Linux
- [ ] On Windows/Linux, iOS functions return `PlatformNotSupported`

## Task Checklist

- [ ] Set up `adapters/ios/` Swift package
- [ ] Implement `AdapterServer.swift` (TCP listener)
- [ ] Implement `CommandHandler.swift` (protocol dispatch)
- [ ] Implement `ElementFinder.swift` (XCUIElement queries)
- [ ] Implement `ActionExecutor.swift` (tap, fill, swipe, screenshot)
- [ ] Implement `HierarchyBuilder.swift` (accessibility tree → JSON)
- [ ] Create `mobileflow-ios` Rust crate
- [ ] Implement simctl wrapper
- [ ] Implement simulator discovery and management
- [ ] Implement XCTest adapter launch
- [ ] Implement TCP client to adapter
- [ ] Implement `IosAdapter` (DeviceAdapter trait)
- [ ] Implement platform stubs for Windows/Linux
- [ ] Wire into `mobileflow devices` CLI command
- [ ] Wire into `mobileflow doctor` CLI command
- [ ] Build sample iOS app for testing
- [ ] Write integration test: same login journey as Android
- [ ] Document iOS setup requirements
- [ ] Document "iOS on Windows/Linux" limitations and CI workaround
