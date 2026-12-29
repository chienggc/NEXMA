# Phase 2 — Android Engine

**Timeline:** Weeks 3–5
**Status:** Not Started
**Platform:** macOS, Windows, Linux (anywhere ADB runs)

## Objective

Build a Kotlin native adapter using UIAutomator 2 that communicates with the Rust engine over a persistent ADB-forwarded socket. Prove the architecture by completing a login journey on an Android emulator.

## Scope

- Kotlin adapter APK/test instrumentation
- ADB device discovery and management from Rust
- UI hierarchy retrieval and element model mapping
- Locator resolution (accessibility ID, text, role, content description)
- Actions: tap, fill, swipe, long-press, screenshot
- Persistent adapter session (no re-launch per command)
- Rust `mobileflow-android` crate for ADB orchestration

## Deliverables

### 1. Kotlin Native Adapter

```
adapters/android/
├── build.gradle.kts
├── settings.gradle.kts
├── src/
│   └── androidTest/kotlin/com/mobileflow/adapter/
│       ├── AdapterServer.kt       # Listens on local socket, routes commands
│       ├── CommandHandler.kt      # Dispatches protocol commands
│       ├── ElementFinder.kt       # UIAutomator element lookup
│       ├── ActionExecutor.kt      # tap, fill, swipe, screenshot
│       ├── HierarchyBuilder.kt    # Builds UiSnapshot from AccessibilityNodeInfo
│       └── Protocol.kt            # JSON request/response models
```

**Key Android dependencies:**
- `androidx.test.uiautomator:uiautomator:2.4+`
- `androidx.test:runner`
- `org.json` or `kotlinx.serialization`

**Adapter lifecycle:**
1. Rust launches the adapter via `adb shell am instrument`
2. Adapter starts a local TCP server inside the instrumentation process
3. Rust forwards the port with `adb forward tcp:LOCAL tcp:DEVICE`
4. Rust connects and sends JSON commands
5. Session persists until explicitly closed or test run ends

### 2. Rust `mobileflow-android` Crate

```
crates/mobileflow-android/
├── src/
│   ├── adb.rs           # ADB command wrapper (devices, forward, shell, push)
│   ├── discovery.rs     # Discover connected devices/emulators
│   ├── adapter.rs       # AndroidAdapter implementing DeviceAdapter trait
│   ├── session.rs       # Manage adapter process lifecycle
│   └── lib.rs
```

**Responsibilities:**
- Detect ADB binary location (PATH, ANDROID_HOME, common install paths)
- List devices via `adb devices`
- Install adapter APK
- Launch instrumentation
- Port-forward and establish TCP connection
- Send protocol commands, receive responses
- Handle adapter crashes (detect disconnect, capture logcat)

### 3. ADB Abstraction

```rust
pub struct Adb {
    path: PathBuf,
}

impl Adb {
    pub fn detect() -> Result<Self>;                             // Find ADB
    pub async fn devices(&self) -> Result<Vec<AdbDevice>>;       // List devices
    pub async fn forward(&self, serial: &str, local: u16, remote: u16) -> Result<()>;
    pub async fn shell(&self, serial: &str, cmd: &str) -> Result<String>;
    pub async fn push(&self, serial: &str, local: &Path, remote: &str) -> Result<()>;
    pub async fn install(&self, serial: &str, apk: &Path) -> Result<()>;
    pub async fn logcat(&self, serial: &str, filter: &str) -> Result<String>;
}
```

Cross-platform: ADB works identically on macOS, Windows, Linux. Use `adb.exe` on Windows.

### 4. Element Model Mapping

Map Android accessibility properties to MobileFlow's common element model:

| Android Property | MobileFlow Property |
|-----------------|-------------------|
| `resourceId` | `testId` |
| `contentDescription` | `accessibilityLabel` |
| `className` | `role` (mapped: `android.widget.Button` → `button`) |
| `text` | `text` |
| `hint` | `placeholder` |
| `enabled` | `enabled` |
| `visible` / `visibleToUser` | `visible` |
| `bounds` | `bounds` (normalized to screen coordinates) |
| `clickable` | `interactive` |
| `focusable` | `focusable` |

### 5. Locator Resolution

Implement the locator pipeline for Android:

| Priority | Strategy | Android Implementation |
|----------|----------|----------------------|
| 1 | `testId` | `UiSelector().resourceId(value)` |
| 2 | `accessibilityLabel` | `UiSelector().description(value)` |
| 3 | `role` + `name` | Class name mapping + text/description filter |
| 4 | `text` | `UiSelector().text(value)` or `.textContains(value)` |
| 5 | `placeholder` | `UiSelector().hint(value)` (API 26+) |

Ambiguity check: if multiple elements match, return an error with the count and suggest a more specific locator.

### 6. Actions

| Action | Implementation |
|--------|---------------|
| `tap` | `UiObject2.click()` |
| `longPress` | `UiObject2.longClick()` |
| `fill` | `UiObject2.clear()` then `UiObject2.setText(text)` |
| `clearText` | `UiObject2.clear()` |
| `swipe` | `UiDevice.swipe(startX, startY, endX, endY, steps)` |
| `screenshot` | `UiDevice.takeScreenshot()` → PNG bytes |
| `getHierarchy` | `UiDevice.dumpWindowHierarchy()` → parse XML → UiSnapshot |

## Implementation Details

### Adapter Communication Flow

```
Rust Engine
    │
    │ TCP (localhost, ADB-forwarded port)
    │ JSON protocol v1
    ▼
Kotlin Adapter (running inside instrumentation on device)
    │
    │ UIAutomator API
    ▼
Android Device / Emulator
```

### Adapter APK Management

The adapter is an `androidTest` instrumentation APK. Build strategy:
1. Pre-build the adapter APK in CI and embed it in the Rust binary (or ship alongside)
2. On first use, `mobileflow` pushes/installs the adapter APK to the device
3. Version-check: if device has an older adapter, reinstall

### Error Handling

- ADB not found → clear error message with install instructions per OS
- Device not authorized → prompt user to accept USB debugging
- Adapter crash → capture logcat, report crash reason, suggest retry
- Element not found → return hierarchy snapshot for debugging
- Action timeout → capture screenshot + hierarchy at timeout point

### `mobileflow doctor` Checks (Android)

- [ ] ADB binary found
- [ ] `ANDROID_HOME` / `ANDROID_SDK_ROOT` set
- [ ] At least one device/emulator connected
- [ ] Device authorized
- [ ] Adapter APK version matches CLI version

## Exit Criteria

- [ ] `mobileflow devices` lists connected Android devices/emulators
- [ ] `mobileflow doctor` validates Android environment
- [ ] Adapter APK builds and installs successfully
- [ ] Persistent session established over ADB-forwarded socket
- [ ] `findElement` resolves accessibility ID, text, and role locators
- [ ] `tap` performs a tap on a resolved element
- [ ] `inputText` enters text into a text field
- [ ] `swipe` scrolls the screen
- [ ] `screenshot` returns a valid PNG
- [ ] `getHierarchy` returns a parseable element tree
- [ ] Complete login journey: launch app → fill username → fill password → tap login → verify dashboard text
- [ ] All Rust code builds on macOS, Windows, Linux
- [ ] Integration tests pass with Android emulator

## Task Checklist

- [ ] Set up `adapters/android/` Gradle project
- [ ] Implement `AdapterServer.kt` (TCP listener)
- [ ] Implement `CommandHandler.kt` (protocol dispatch)
- [ ] Implement `ElementFinder.kt` (UIAutomator locators)
- [ ] Implement `ActionExecutor.kt` (tap, fill, swipe, screenshot)
- [ ] Implement `HierarchyBuilder.kt` (XML → JSON element tree)
- [ ] Create `mobileflow-android` Rust crate
- [ ] Implement ADB detection and device listing
- [ ] Implement adapter APK installation
- [ ] Implement adapter process launch via instrumentation
- [ ] Implement ADB port forwarding
- [ ] Implement TCP client to adapter
- [ ] Implement `AndroidAdapter` (DeviceAdapter trait)
- [ ] Wire into `mobileflow devices` CLI command
- [ ] Wire into `mobileflow doctor` CLI command
- [ ] Write integration test: login journey on emulator
- [ ] Build sample Android app for testing
- [ ] Document Android setup requirements
