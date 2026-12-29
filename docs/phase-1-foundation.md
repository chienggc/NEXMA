# Phase 1 — Architecture Foundation

**Timeline:** Weeks 1–2
**Status:** Not Started

## Objective

Establish the project skeleton: Rust workspace, TypeScript monorepo, JSON protocol spec, CLI skeleton, device adapter trait, mock adapter, and CI pipeline. Everything must build and pass on macOS, Windows, and Linux.

## Scope

- Rust workspace with crate structure
- pnpm monorepo with package structure
- JSON protocol specification (v1)
- CLI skeleton (`mobileflow` binary)
- Device adapter trait definition
- Mock adapter for protocol testing
- GitHub Actions CI (3-OS matrix)
- Cross-platform filesystem/process abstractions

## Deliverables

### 1. Rust Workspace

```
Cargo.toml (workspace)
crates/
  mobileflow-core/        # Shared types: Element, Locator, DeviceInfo, Error
  mobileflow-engine/      # Executor stub, Session struct
  mobileflow-protocol/    # Protocol types, JSON serialization
  mobileflow-device/      # DeviceAdapter trait, MockAdapter
  mobileflow-cli/         # Binary entry point
```

**Key dependencies (initial):**
- `tokio` — async runtime
- `serde` / `serde_json` — serialization
- `clap` — CLI argument parsing
- `tracing` / `tracing-subscriber` — structured logging
- `thiserror` — error types
- `uuid` — session IDs

### 2. Device Adapter Trait

```rust
#[async_trait]
pub trait DeviceAdapter: Send + Sync {
    async fn connect(&mut self) -> Result<DeviceInfo>;
    async fn disconnect(&mut self) -> Result<()>;
    async fn launch_app(&self, app_id: &str) -> Result<()>;
    async fn terminate_app(&self, app_id: &str) -> Result<()>;
    async fn get_hierarchy(&self) -> Result<UiSnapshot>;
    async fn find_element(&self, locator: &Locator) -> Result<ElementRef>;
    async fn find_elements(&self, locator: &Locator) -> Result<Vec<ElementRef>>;
    async fn tap(&self, element: &ElementRef) -> Result<()>;
    async fn input_text(&self, element: &ElementRef, text: &str) -> Result<()>;
    async fn clear_text(&self, element: &ElementRef) -> Result<()>;
    async fn swipe(&self, gesture: &Gesture) -> Result<()>;
    async fn screenshot(&self) -> Result<Vec<u8>>;
    async fn device_info(&self) -> Result<DeviceInfo>;
}
```

### 3. JSON Protocol (v1)

**Request:**
```json
{
  "protocolVersion": "1",
  "sessionId": "uuid",
  "requestId": "uuid",
  "command": "findElement",
  "payload": {
    "strategy": "accessibilityId",
    "value": "login.submit"
  },
  "timeout": 5000
}
```

**Response:**
```json
{
  "protocolVersion": "1",
  "requestId": "uuid",
  "success": true,
  "data": { "elementId": "elem-123", "visible": true, "enabled": true },
  "error": null
}
```

**Commands to define in v1:**
- `createSession` / `deleteSession`
- `launchApp` / `terminateApp`
- `getHierarchy`
- `findElement` / `findElements`
- `tap` / `inputText` / `clearText` / `swipe`
- `screenshot`
- `getDeviceInfo`

**Error codes:**
- `SESSION_NOT_FOUND`, `ELEMENT_NOT_FOUND`, `ELEMENT_NOT_VISIBLE`
- `ELEMENT_NOT_ENABLED`, `TIMEOUT`, `ADAPTER_ERROR`, `PROTOCOL_ERROR`

### 4. CLI Skeleton

```
mobileflow init [name]       # Scaffold a new test project
mobileflow doctor            # Check environment (ADB, Xcode, Node, etc.)
mobileflow devices           # List connected/available devices
mobileflow test [filter]     # Run tests
mobileflow inspect           # Launch interactive inspector
mobileflow --version
mobileflow --help
```

Phase 1 implements the argument parsing and stub handlers. Real implementations come in later phases.

### 5. Mock Adapter

A `MockAdapter` implementing `DeviceAdapter` that:
- Returns a canned UI hierarchy with known elements
- Responds to `findElement` with predictable results
- Accepts `tap` / `inputText` and records the calls
- Returns a static screenshot (embedded test PNG)

Purpose: validate the engine ↔ adapter protocol without real devices.

### 6. TypeScript Monorepo Skeleton

```
package.json (pnpm workspace root)
pnpm-workspace.yaml
packages/
  core/           # @mobileflow/core — empty package, TypeScript config
  test/           # @mobileflow/test — empty package
  config/         # @mobileflow/config — empty package
tsconfig.base.json
```

Phase 1 only sets up the structure, `tsconfig`, and `package.json` files. SDK implementation is Phase 4.

### 7. CI Pipeline

`.github/workflows/ci.yml`:
- **Matrix:** `[ubuntu-latest, macos-latest, windows-latest]`
- **Rust:** `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt --check`
- **Node:** `pnpm install`, `pnpm build`, `pnpm test`
- Cache: Cargo registry + target dir, pnpm store

## Implementation Details

### Cross-Platform Considerations

- Use `std::path::PathBuf` everywhere, never hardcode `/` separators
- Use `dirs` crate for config directories (`~/.mobileflow/` on Unix, `%APPDATA%\mobileflow\` on Windows)
- Use `tokio::process::Command` for spawning subprocesses
- Conditional compilation for platform-specific code: `#[cfg(target_os = "macos")]`
- iOS crate compiles on all platforms but all functions return `Error::PlatformNotSupported` on non-macOS
- Test all string handling with paths containing spaces (Windows default)

### Crate Dependency Graph

```
mobileflow-cli
  ├── mobileflow-engine
  │     ├── mobileflow-core
  │     ├── mobileflow-protocol
  │     └── mobileflow-device
  │           └── mobileflow-core
  └── mobileflow-protocol
        └── mobileflow-core
```

## Exit Criteria

- [ ] `cargo build` succeeds on macOS, Windows, Linux
- [ ] `cargo test` passes on all 3 OSes
- [ ] `mobileflow --version` prints version
- [ ] `mobileflow doctor` runs (reports stubs)
- [ ] `mobileflow devices` runs (reports "no adapters configured")
- [ ] Mock adapter round-trip: engine sends command → mock responds → engine returns result
- [ ] Protocol types serialize/deserialize correctly
- [ ] CI green on all 3 OSes
- [ ] pnpm workspace builds with empty packages
- [ ] JSON protocol v1 spec documented in `docs/protocol-v1.md`

## Task Checklist

- [ ] Initialize git repo
- [ ] Create `Cargo.toml` workspace
- [ ] Create `mobileflow-core` crate (types, errors)
- [ ] Create `mobileflow-protocol` crate (request/response, serde)
- [ ] Create `mobileflow-device` crate (trait, MockAdapter)
- [ ] Create `mobileflow-engine` crate (session, executor stub)
- [ ] Create `mobileflow-cli` crate (Clap commands)
- [ ] Write protocol v1 spec doc
- [ ] Write mock adapter unit tests
- [ ] Write engine ↔ mock adapter integration test
- [ ] Create pnpm workspace skeleton
- [ ] Create `@mobileflow/core` empty package
- [ ] Create `@mobileflow/test` empty package
- [ ] Create `@mobileflow/config` empty package
- [ ] Set up GitHub Actions CI workflow
- [ ] Verify builds on macOS, Windows, Linux
- [ ] Write README with project overview
