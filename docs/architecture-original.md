# MobileFlow — Original Technical Architecture & Implementation Blueprint

> This is the original architecture proposal, preserved for reference. The refined, actionable plans are in the `phase-*.md` files.

## Architecture Proposal
- Android + iOS
- Rust + TypeScript

A completely new mobile automation framework — not an Appium wrapper or replacement WebDriver server. Own execution engine, locator system, test API, device management, reporting and debugging experience.

**Guiding principle:** Mobile automation should feel as simple as Playwright, execute as efficiently as possible through native mobile automation interfaces, and require significantly less configuration than traditional Appium projects.

## Product Vision

A developer should be able to write:
```typescript
test("Customer login", async ({ device }) => {
    const login = device.screen("Login");
    await login.fill("Username", "john");
    await login.fill("Password", "secret");
    await login.tap("Login");
    await expect(device.screen("Dashboard")).toBeVisible();
});
```

Without requiring: Appium server, WebDriver capabilities, XPath expressions, arbitrary sleeps, manual device sessions, platform-specific tests, or separate screenshot infrastructure.

## Seven Design Principles

| Principle | Design Decision |
|-----------|----------------|
| Lightweight | Rust execution engine |
| Cross-platform | Shared API, separate native adapters |
| Easy authoring | TypeScript SDK |
| Reliable | Automatic synchronisation and deterministic execution |
| Maintainable | Semantic locators and test IDs |
| Observable | Screenshots, logs, traces and reports |
| Extensible | Plugin-based platform adapters |

## Five-Layer Architecture

| Layer | Components |
|-------|-----------|
| 1. Developer Experience | TypeScript SDK, Test API, Assertions, Fixtures |
| 2. Rust Automation Engine | Execution, Locators, Waits, Sessions, Scheduling |
| 3. Native Adapter Interface | Android (Kotlin + UIAutomator), iOS (Swift + XCTest) |
| 4. Device Management | ADB, Emulator, Simulator, Physical devices |
| 5. Observability | Screenshots, Logs, Traces, HTML reports |

**Key invariant:** TypeScript SDK never directly communicates with Android or iOS. It communicates with the Rust engine. The engine communicates with the native adapters.

## Locator Resolution Priority

| Priority | Strategy | Description |
|----------|----------|-------------|
| 1 | Accessibility ID / Test ID | Most reliable |
| 2 | Accessibility label | Semantic identification |
| 3 | Role + accessible name | Button, textbox, switch |
| 4 | Visible text | User-visible content |
| 5 | Placeholder / hint | Form identification |
| 6 | Scoped screen locator | Container-based search |
| 7 | Native selector | Advanced fallback |
| 8 | XPath | Last resort |

## Technology Stack

| Area | Technology |
|------|-----------|
| Core engine | Rust (Tokio, Serde, Clap, Tracing) |
| Android | Kotlin + UIAutomator |
| iOS | Swift + XCTest/XCUITest |
| Test API | TypeScript |
| Test runner | Vitest |
| Protocol | Versioned JSON |
| CLI | Clap |
| Logging | Tracing |

## Implementation Roadmap (Original)

| Milestone | Timeline | Deliverables |
|-----------|----------|-------------|
| 1. Architecture Foundation | Weeks 1–2 | Repo, workspace, protocol, CLI skeleton, CI |
| 2. Android Engine | Weeks 3–5 | Kotlin adapter, ADB, UIAutomator, login journey |
| 3. iOS Engine | Weeks 6–8 | Swift adapter, XCTest, simulator, login journey |
| 4. TypeScript API | Weeks 9–10 | SDK, locators, screen registry, Vitest, assertions |
| 5. Reliability & Reporting | Weeks 11–12 | Diagnostics, reports, timeouts, parallel execution |
| 6. Developer Experience | Weeks 13–16 | Inspector, scaffolding, doctor, docs, examples |

## MVP Performance Targets

| Metric | Target |
|--------|--------|
| Engine idle memory | < 50 MB |
| Locator resolution overhead | < 200 ms |
| Command transport overhead | < 50 ms |
| Framework startup | < 2 seconds |
| Test reliability | >= 99% |

## Long-Term Product Layers

| Layer | Description |
|-------|-----------|
| MobileFlow Core (open source) | Engine, adapters, SDK, CLI, test execution |
| MobileFlow Studio (future) | Inspector, recorder, selector generator, dashboard |
| MobileFlow Cloud (future commercial) | Hosted devices, parallel execution, team features |
