# NEXMA

**Cross-platform mobile automation. Playwright-inspired API, Rust engine, native adapters.**

[![CI](https://github.com/chienggc/NEXMA/actions/workflows/ci.yml/badge.svg)](https://github.com/chienggc/NEXMA/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platforms: macOS | Windows | Linux](https://img.shields.io/badge/Platforms-macOS%20%7C%20Windows%20%7C%20Linux-brightgreen.svg)](#platform-support)

---

## What is NEXMA?

NEXMA is a new-generation mobile automation framework. Write one TypeScript test, run it on Android and iOS — no Appium server, no XPath, no arbitrary sleeps.

```typescript
import { test, expect } from "@nexma/test";

test("Customer login", async ({ device }) => {
  const login = device.screen("Login");

  await login.fill("Username", "john");
  await login.fill("Password", "secret");
  await login.tap("Login");

  await expect(device.screen("Dashboard")).toBeVisible();
});
```

## Features

- **No Appium server** — Rust engine talks directly to native adapters
- **Cross-platform** — one API for Android and iOS
- **Semantic locators** — test IDs, roles, labels, text — not XPath
- **Automatic waiting** — visibility, enabled state, and stability checks before every action
- **Playwright-inspired API** — familiar if you've used Playwright
- **Fast** — Rust execution engine, persistent native adapter sessions
- **Reliable** — deterministic execution, no AI-based guessing in the core
- **Observable** — screenshots, UI hierarchy, logs, and HTML reports on failure

## Platform Support

| Component | macOS | Windows | Linux |
| --------------- | ----- | ------- | ----- |
| Rust engine     | Yes   | Yes     | Yes   |
| CLI             | Yes   | Yes     | Yes   |
| TypeScript SDK  | Yes   | Yes     | Yes   |
| Inspector       | Yes   | Yes     | Yes   |
| Android adapter | Yes   | Yes     | Yes   |
| iOS adapter     | Yes   | No      | No    |

Windows and Linux users get full Android support. iOS requires macOS (Apple platform restriction).

## Architecture

```
Layer 1 — TypeScript SDK
         Test API · Assertions · Fixtures · Screen Registry

Layer 2 — Rust Automation Engine
         Execution · Locators · Waits · Sessions · Scheduling

Layer 3 — Native Adapter Interface (JSON protocol)
         ┌──────────────────────┐  ┌──────────────────────┐
         │  Android             │  │  iOS                 │
         │  Kotlin + UIAutomator│  │  Swift + XCUITest    │
         └──────────────────────┘  └──────────────────────┘

Layer 4 — Device Management
         ADB · Emulators · simctl · Simulators · Physical

Layer 5 — Observability
         Screenshots · Logs · Traces · HTML Reports
```

**Key invariant:** The TypeScript SDK never talks directly to Android or iOS. It talks to the Rust engine. The engine talks to native adapters.

## Quick Start

```bash
# Install the CLI
npm install -g @nexma/cli

# Create a new test project
nexma init my-tests
cd my-tests

# Check your environment
nexma doctor

# Run tests
nexma test
```

## Project Status

NEXMA is in **early development**. The architecture is defined, core types are implemented, and the project scaffold is in place. See [docs/plan-overview.md](docs/plan-overview.md) for the roadmap.

| Phase | Status |
| ----- | ------ |
| 1 — Architecture Foundation | In Progress |
| 2 — Android Engine | Not Started |
| 3 — iOS Engine | Not Started |
| 4 — TypeScript SDK | Not Started |
| 5 — Reliability & DX | Not Started |

## Repository Structure

```
nexma/
├── crates/                 # Rust workspace
│   ├── nexma-core/    #   Shared types, element model, errors
│   ├── nexma-engine/  #   Executor, sessions, waits
│   ├── nexma-locator/ #   Locator resolution pipeline
│   ├── nexma-device/  #   Device adapter trait
│   ├── nexma-protocol/#   JSON protocol types
│   ├── nexma-android/ #   Android Rust-side code
│   ├── nexma-ios/     #   iOS Rust-side code
│   ├── nexma-reporter/#   HTML report generation
│   ├── nexma-inspector/#  Inspector backend
│   └── nexma-cli/     #   CLI binary
├── adapters/               # Native platform adapters
│   ├── android/            #   Kotlin + UIAutomator
│   └── ios/                #   Swift + XCUITest
├── packages/               # TypeScript monorepo
│   ├── sdk/                #   @nexma/core
│   ├── test/               #   @nexma/test (Vitest)
│   ├── config/             #   @nexma/config
│   └── cli/                #   @nexma/cli (Node)
├── docs/                   # Architecture and phase plans
└── examples/               # Sample test projects
```

## Contributing

NEXMA is not yet accepting external contributions. Watch this space — contribution guidelines will be published as the project matures.

## License

[MIT](LICENSE)
