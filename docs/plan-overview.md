# MobileFlow — Master Plan Overview

A new-generation mobile automation framework: Playwright-inspired API, Rust execution engine, native platform adapters.

## Status

| Phase | Name | Weeks | Status |
|-------|------|-------|--------|
| 1 | Architecture Foundation | 1–2 | Not Started |
| 2 | Android Engine | 3–5 | Not Started |
| 3 | iOS Engine | 6–8 | Not Started |
| 4 | TypeScript SDK | 9–10 | Not Started |
| 5 | Reliability, Reporting & DX | 11–16 | Not Started |

Each phase has a detailed plan: `phase-N-*.md` in this directory.

## Technology Stack

| Area | Technology | Notes |
|------|-----------|-------|
| Core engine | Rust (Tokio, Serde, Clap, Tracing) | Cross-platform binary |
| Android adapter | Kotlin + UIAutomator 2 | Runs anywhere ADB runs |
| iOS adapter | Swift + XCTest/XCUITest | macOS-only (Apple restriction) |
| Test API | TypeScript (Node.js) | npm distribution |
| Test runner | Vitest (initially) | Replaceable later |
| Package manager | pnpm (TS) / Cargo (Rust) | Monorepo |
| Protocol | Versioned JSON over local IPC | Debuggable, upgrade to binary later |
| CI/CD | GitHub Actions | macOS + Windows + Linux matrix |

## Platform Support Matrix

| Component | macOS | Windows | Linux |
|-----------|-------|---------|-------|
| Rust engine | Yes | Yes | Yes |
| CLI (`mobileflow`) | Yes | Yes | Yes |
| TypeScript SDK | Yes | Yes | Yes |
| Inspector | Yes | Yes | Yes |
| Android adapter | Yes | Yes | Yes |
| iOS adapter | Yes | No | No |
| iOS simulator | Yes | No | No |
| iOS physical device | Yes | No | No |

**Windows/Linux users** get full Android support. iOS requires macOS locally or a macOS CI runner.

## Architecture Layers

```
Layer 1 — TypeScript SDK (test API, assertions, fixtures)
Layer 2 — Rust Engine (execution, locators, waits, sessions)
Layer 3 — Native Adapter Interface (standardised JSON protocol)
           ├── Android (Kotlin + UIAutomator 2 + ADB)
           └── iOS (Swift + XCTest/XCUITest)
Layer 4 — Device Management (ADB, simctl, emulators, physical)
Layer 5 — Observability (screenshots, logs, traces, HTML reports)
```

**Key invariant:** TypeScript SDK never talks directly to Android/iOS. It talks to the Rust engine. The engine talks to native adapters.

## Decisions Log

| # | Decision | Rationale | Date |
|---|----------|-----------|------|
| 1 | Rust for engine, not Node/Go | Performance, single binary, cross-platform | — |
| 2 | Vitest over custom runner for MVP | Focus on automation engine, not test infra | — |
| 3 | JSON protocol before binary | Debuggability; benchmark later | — |
| 4 | No Appium compat layer in V1 | Avoids legacy constraints | — |
| 5 | No AI-based locator matching in core | Core must be deterministic | — |
| 6 | Persistent adapter sessions | Avoid re-launching instrumentation per command | — |
| 7 | iOS support = macOS only | Apple platform restriction, not a design choice | — |

## Risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| Android UIAutomator API changes | Adapter breaks | Isolate behind adapter trait; keep implementation swappable |
| iOS Xcode version dependency | Adapter breaks on upgrade | Pin tested Xcode version; CI matrix across versions |
| Element references go stale | Flaky tests | Re-resolve from fresh UI snapshot before each action |
| Cross-platform accessibility differences | Same locator fails on other OS | Normalize native properties into common element model; allow per-platform mapping |
| Animation-induced flakiness | Intermittent failures | Stability checks + configurable wait conditions |
| Non-idempotent action retries | Double payment, duplicate submit | Never auto-retry after uncertain execution of non-idempotent actions |
| Parallel execution resource conflicts | Test interference | One isolated session per device; no shared state |
| Native adapter crashes mid-session | Test hangs | Health-check heartbeat; session recovery with diagnostic capture |
| Windows users expect iOS support | Confusion | Document clearly; provide macOS CI guidance |

## Repository Structure (Target)

```
mobileflow/
├── Cargo.toml                    # Rust workspace root
├── package.json                  # pnpm workspace root
├── pnpm-workspace.yaml
├── crates/
│   ├── mobileflow-core/          # Shared types, element model, errors
│   ├── mobileflow-engine/        # Executor, session, scheduler, waits
│   ├── mobileflow-locator/       # Locator resolution pipeline
│   ├── mobileflow-device/        # Device manager trait + implementations
│   ├── mobileflow-protocol/      # JSON protocol types + (de)serialization
│   ├── mobileflow-android/       # Android-specific Rust code (ADB, adapter launch)
│   ├── mobileflow-ios/           # iOS-specific Rust code (simctl, adapter launch)
│   ├── mobileflow-reporter/      # HTML report generation
│   ├── mobileflow-inspector/     # Inspector backend
│   └── mobileflow-cli/           # CLI binary
├── adapters/
│   ├── android/                  # Kotlin UIAutomator adapter (Gradle)
│   └── ios/                      # Swift XCTest adapter (Swift Package)
├── packages/
│   ├── core/                     # @mobileflow/core
│   ├── test/                     # @mobileflow/test (Vitest integration)
│   ├── config/                   # @mobileflow/config
│   └── inspector/                # @mobileflow/inspector (web UI)
├── examples/
├── tests/
├── docs/
└── .github/workflows/
```
