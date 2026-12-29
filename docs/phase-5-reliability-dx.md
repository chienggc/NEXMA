# Phase 5 — Reliability, Reporting & Developer Experience

**Timeline:** Weeks 11–16
**Status:** Not Started
**Platform:** macOS, Windows, Linux (inspector & reports); macOS for iOS features

## Objective

Harden the framework for production use. Add failure diagnostics, HTML reports, parallel execution, an interactive inspector, project scaffolding, environment validation, and documentation. A new developer should be able to install MobileFlow and run their first test without manually configuring native automation infrastructure.

## Scope

- Failure diagnostics (screenshot + hierarchy + logs on failure)
- HTML test report generation
- Timeout and retry configuration
- Session recovery on adapter crash
- Parallel device execution
- Interactive inspector (`mobileflow inspect`)
- Project scaffolding (`mobileflow init`)
- `mobileflow doctor --fix`
- Performance benchmarking
- Documentation and example projects

## Deliverables

### 1. Failure Diagnostics

On every test failure, automatically capture:
- **Screenshot** at the moment of failure
- **UI hierarchy** (JSON) for the current screen
- **Adapter logs** (last N lines of logcat / XCTest output)
- **Command trace** (sequence of commands leading to failure)

Output structure:
```
test-results/
├── login-test/
│   ├── failure-screenshot.png
│   ├── failure-hierarchy.json
│   ├── trace.json
│   └── adapter-logs.txt
```

### 2. HTML Test Report

```
crates/mobileflow-reporter/
├── src/
│   ├── report.rs          # Report data model
│   ├── html.rs            # HTML generation (embedded template)
│   ├── assets.rs          # Embedded CSS/JS for the report
│   └── lib.rs
```

Report includes:
- Test summary (pass/fail/skip counts, duration)
- Per-test detail with screenshots
- Failure screenshots inline
- Execution timeline
- Device info
- Filter and search

Generated after test run: `mobileflow-report/index.html`

### 3. Timeout & Retry Configuration

```toml
# mobileflow.config.ts timeouts
timeout: 10000           # Default action timeout
expect.timeout: 5000     # Assertion polling timeout
navigation.timeout: 15000  # App launch / screen transition

# Retry
execution.retries: 1     # Retry failed tests N times
execution.retryDelay: 1000
```

**Safety rules (enforced in engine):**
- Locator resolution: retryable (element may not have appeared yet)
- Visibility/enabled checks: retryable (animation may be in progress)
- Assertions: retryable (state may be transitioning)
- Non-idempotent actions after uncertain result: NOT retryable

### 4. Session Recovery

When a native adapter crashes or disconnects:
1. Detect disconnect (TCP socket closed / heartbeat missed)
2. Capture diagnostic state (last command, adapter logs)
3. Attempt adapter restart (re-launch instrumentation / XCTest)
4. Re-establish session
5. Report recovery to test (allow retry if configured)
6. If recovery fails, fail the test with full diagnostics

Heartbeat: engine pings adapter every 5s. If 3 pings missed, declare crash.

### 5. Parallel Device Execution

```typescript
defineConfig({
  execution: {
    workers: 2,  // Run tests across 2 devices simultaneously
  },
  devices: {
    android: [
      { serial: "emulator-5554", appId: "com.example.app" },
      { serial: "emulator-5556", appId: "com.example.app" },
    ],
  },
});
```

**Implementation:**
- One Rust engine session per device
- Test distribution: Vitest workers, each claiming a device
- Device pool: engine manages available/busy device slots
- Isolation: each device gets its own adapter session, no shared state

### 6. Interactive Inspector

```
mobileflow inspect [--platform android|ios] [--device <serial>]
```

**Architecture:**
```
Terminal (mobileflow inspect)
    │
    │ Launches
    ▼
Rust Inspector Backend (crates/mobileflow-inspector)
    │
    │ Serves on localhost
    ▼
Browser UI (packages/inspector — React/Preact SPA)
    │
    │ WebSocket
    ▼
Rust Engine → Native Adapter → Device
```

**Inspector panels:**
| Panel | Content |
|-------|---------|
| Device | Device name, OS, resolution |
| Screenshot | Live device screenshot (auto-refresh) |
| Element Tree | Hierarchical UI element list |
| Properties | Selected element: text, label, ID, role, bounds |
| Selector | Generated MobileFlow locator code |
| Actions | Tap, fill, swipe buttons for quick testing |

**Selector generation priority:**
1. If element has `testId` → `device.getByTestId("...")`
2. If element has unique role + name → `device.getByRole("button", { name: "..." })`
3. If element has unique text → `device.getByText("...")`
4. If none are unique → show warning, suggest adding accessibility ID

### 7. Project Scaffolding

```
mobileflow init my-app-tests
```

Generates:
```
my-app-tests/
├── package.json
├── tsconfig.json
├── mobileflow.config.ts
├── tests/
│   └── example.test.ts
├── screens/
│   └── login.ts
└── .gitignore
```

Interactive prompts:
- Target platforms: Android / iOS / Both
- App ID / Bundle ID
- Test directory name
- Package manager preference (pnpm / npm / yarn)

### 8. `mobileflow doctor --fix`

| Check | Fix |
|-------|-----|
| ADB not in PATH | Add `ANDROID_HOME/platform-tools` to PATH (suggest, don't modify) |
| Xcode CLI tools missing | Run `xcode-select --install` |
| No simulator available | Offer to create one via `simctl` |
| Adapter APK outdated | Reinstall adapter |
| Node.js version too old | Show download link |
| pnpm not installed | Offer `npm install -g pnpm` |

**Philosophy:** Explain what's wrong. Offer explicit fixes. Never silently modify the user's environment.

### 9. Performance Benchmarking

Benchmark against:
| Framework | Why |
|-----------|-----|
| Appium + UiAutomator2 | Traditional baseline |
| Maestro | Lightweight baseline |
| MobileFlow | Our implementation |

**Metrics:**
| Scenario | Measurement |
|----------|------------|
| Framework startup | Time to first command ready |
| Device discovery | Time to detect device |
| App launch | Time until app interactive |
| Element discovery | Locator resolution latency |
| Tap | Command round-trip |
| Text input | Fill completion latency |
| Full login flow | End-to-end |
| 100 runs | Reliability rate |

**Targets (not promises):**
- Engine idle memory: < 50 MB
- Locator resolution overhead: < 200 ms
- Command transport overhead: < 50 ms
- Framework startup: < 2 seconds (excluding native adapter)
- Reliability: >= 99% on stable test app

Publish results in `docs/benchmarks.md` with methodology.

### 10. Documentation

```
docs/
├── getting-started.md        # Install, init, first test
├── api-reference.md          # Full SDK API
├── configuration.md          # mobileflow.config.ts options
├── locators.md               # Locator strategies and best practices
├── screens.md                # Screen registry guide
├── auto-waiting.md           # How auto-wait works
├── assertions.md             # Available matchers
├── android-setup.md          # Android environment setup
├── ios-setup.md              # iOS environment setup (macOS only)
├── windows-guide.md          # Windows-specific guide (Android only)
├── inspector.md              # Using the inspector
├── ci-setup.md               # GitHub Actions, GitLab CI examples
├── migration-from-appium.md  # Guide for teams switching
├── protocol-v1.md            # JSON protocol spec
├── benchmarks.md             # Performance comparison
└── faq.md
```

### 11. Example Projects

```
examples/
├── android-login/            # Android-only login test
├── ios-login/                # iOS-only login test
├── cross-platform-login/     # Same test, both platforms
├── screen-registry/          # Using defineScreen
├── parallel-devices/         # Multi-device execution
└── sample-apps/
    ├── android/              # Simple Android app for testing
    └── ios/                  # Simple iOS app for testing
```

## Exit Criteria

- [ ] Test failures produce screenshot + hierarchy + logs automatically
- [ ] HTML report generates after test run with pass/fail summary
- [ ] Session recovery handles adapter crash gracefully
- [ ] Parallel execution works across 2+ devices
- [ ] `mobileflow inspect` launches browser-based inspector
- [ ] Inspector shows live screenshot, element tree, and generated selectors
- [ ] `mobileflow init` scaffolds a working test project
- [ ] `mobileflow doctor` checks all dependencies with clear output
- [ ] `mobileflow doctor --fix` offers actionable fixes
- [ ] Performance benchmarks documented vs Appium and Maestro
- [ ] Getting-started guide: install → first passing test in < 15 minutes
- [ ] All example projects run successfully
- [ ] A new developer can complete the getting-started guide without help

## Task Checklist

### Reliability
- [ ] Implement failure screenshot capture
- [ ] Implement failure hierarchy dump
- [ ] Implement adapter log capture on failure
- [ ] Implement command trace recording
- [ ] Implement session heartbeat and crash detection
- [ ] Implement adapter restart and session recovery
- [ ] Implement non-idempotent action safety guard
- [ ] Write reliability integration tests (kill adapter mid-test)

### Reporting
- [ ] Implement report data model
- [ ] Implement HTML report generator
- [ ] Embed CSS/JS in report (single-file HTML)
- [ ] Add screenshot embedding in report
- [ ] Add execution timeline visualization
- [ ] Wire Vitest reporter to generate report data

### Parallel Execution
- [ ] Implement device pool in engine
- [ ] Implement device claim/release for Vitest workers
- [ ] Implement per-device session isolation
- [ ] Test with 2 Android emulators in parallel

### Inspector
- [ ] Implement inspector backend (Rust HTTP + WebSocket server)
- [ ] Implement screenshot streaming
- [ ] Implement element tree API
- [ ] Implement element selection → properties
- [ ] Implement locator generation
- [ ] Build inspector web UI
- [ ] Wire `mobileflow inspect` CLI command

### Developer Experience
- [ ] Implement `mobileflow init` scaffolding
- [ ] Implement `mobileflow doctor` full checks
- [ ] Implement `mobileflow doctor --fix` suggestions
- [ ] Write getting-started documentation
- [ ] Write API reference documentation
- [ ] Write platform setup guides (Android, iOS, Windows)
- [ ] Write CI setup guide
- [ ] Create example projects
- [ ] Build sample Android test app
- [ ] Build sample iOS test app
- [ ] Run performance benchmarks and document results
