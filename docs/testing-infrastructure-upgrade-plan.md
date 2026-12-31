# Testing Infrastructure Upgrade Plan

This document defines the eight-phase plan to upgrade the Ewe User Interface (UI) testing stack.
The plan adapts proven reliability, isolation, and speed patterns from `maestro-runner`, `exact`, and our internal browser isolation audit.

## Glossary

| Abbreviation | Full Term | Plain Definition |
| :--- | :--- | :--- |
| ADB | Android Debug Bridge | The host command tool that controls Android devices and emulators. |
| ANR | Application Not Responding | An Android runtime freeze where the main thread stops handling input. |
| APNG | Animated Portable Network Graphics | An animated image format built from PNG frames. |
| APK | Android Package | An installable Android application archive. |
| AX | Accessibility | The semantic tree of roles, names, and states exposed to assistive tools. |
| BiDi | Bidirectional WebDriver | The standard WebSocket protocol that drives Firefox. |
| CDP | Chrome DevTools Protocol | The JSON-RPC WebSocket protocol that drives Chromium. |
| CI | Continuous Integration | Automated build and test execution on code changes. |
| CPU | Central Processing Unit | The main processor of a host machine. |
| CSS | Cascading Style Sheets | The layout and styling language of web documents. |
| DEX | Dalvik Executable | The compiled bytecode archive loaded by the Android runtime. |
| DFS | Depth-First Search | A tree traversal order that visits each parent before its children. |
| DOM | Document Object Model | The live tree of elements inside a web page. |
| FNV-1a | Fowler-Noll-Vo 1a | A fast non-cryptographic 64-bit hash function for tree snapshots. |
| GPUI | Graphical Processing Unit Interface | The native desktop rendering surface for Ewe UI. |
| HTML | Hypertext Markup Language | The markup format for web pages and test reports. |
| HTTP | Hypertext Transfer Protocol | The request and response protocol for web services. |
| iOS | iPhone Operating System | The Apple mobile operating system and its simulator runtime. |
| JS | JavaScript | The scripting language executed inside web browsers. |
| JSON | JavaScript Object Notation | The structured text format for protocol messages and reports. |
| LMKD | Low Memory Killer Daemon | The Android system daemon that terminates processes under memory pressure. |
| MB | Megabytes | A unit of disk or memory size equal to one million bytes. |
| NDJSON | Newline-Delimited JavaScript Object Notation | A stream format with one JSON object per line. |
| OS | Operating System | The host or device system software. |
| PGID | Process Group Identifier | The Unix identifier that groups a process with its children. |
| PID | Process Identifier | The numeric identifier of one running OS process. |
| PNG | Portable Network Graphics | The lossless image format for screenshots and visual checks. |
| RAF | Request Animation Frame | The browser callback that runs before the next paint frame. |
| RAII | Resource Acquisition Is Initialization | The Rust pattern that releases resources in `Drop`. |
| RAM | Random Access Memory | The main volatile memory of a host machine. |
| RPC | Remote Procedure Call | A structured command sent across a process or network boundary. |
| SHA-256 | Secure Hash Algorithm 256 | A cryptographic hash function used to verify file bytes. |
| SSIM | Structural Similarity Index Measure | A perceptual image similarity score between two frames. |
| UI | User Interface | The visual controls and views that a user interacts with. |
| URL | Uniform Resource Locator | A web address that identifies a network resource. |
| XML | Extensible Markup Language | The structured markup format used for JUnit test reports. |

## Architecture Overview

```mermaid
flowchart TD
    CI["foundation_ci (Leases, Pool Scheduler, Sharding, Reports)"]
    BrowserPool["foundation_browser (Single-Occupancy Chromium Pool)"]
    NativeDrivers["foundation_ui_native + foundation_mobile (Persistent Mobile Drivers)"]
    Chromium["Chromium (Isolated BrowserContext per Test)"]
    Android["Android Emulator (InProcessAndroidWindowObserver.kt)"]
    IOS["iOS Simulator (InProcessWindowObserver.swift + On-Demand Diagnostics)"]

    CI --> BrowserPool
    CI --> NativeDrivers
    BrowserPool --> Chromium
    NativeDrivers --> Android
    NativeDrivers --> IOS
```

*Figure 1: The test coordinator schedules isolated browser contexts and persistent native mobile drivers under bounded resource pools.*

## Design Constraints

Every phase follows five mandatory engineering rules:

1. Keep all tests in crate `tests/` directories. Never add inline `#[cfg(test)]` modules.
2. Make all limits configurable fields on configuration structs with conservative defaults. Never hardcode caps that can exhaust host RAM or CPU.
3. Inject time through `foundation_context::Clock`. Never call `SystemTime::now()` in core logic.
4. Keep changes disjoint across active workers. Do not edit files owned by another active phase until that phase completes.
5. Verify every phase with `cargo test --offline --locked --profile uat`, `cargo clippy --offline --locked --profile uat --all-targets -- -D warnings`, and `rustfmt --edition 2021 --check`.

---

## Phase 1: Runner Leases, Pre-Build, and Persistent Mobile Drivers

Status: **COMPLETE (merged in PR `#3062`)**.

### File Ownership

- **Phase 1A (`ebe41482`)**: `backends/foundation_ci/src/mobile_test.rs`, `ci/mobile-tests.yaml`.
- **Phase 1B (`12778ca4`)**: `backends/foundation_ui_native/`, `backends/foundation_mobile/`, `mobile/android/`, `mobile/ios/`.

### Deliverables

1. **PID and `lstart` Device Leases (`foundation_ci`)**:
   - Store machine-wide device leases with PID and start timestamp (`ps -p <pid> -o lstart=` in Coordinated Universal Time).
   - Detect PID reuse and reclaim stale leases safely before device acquisition.
2. **Pre-Build Once and Device Preflight (`foundation_ci`)**:
   - Build test binaries and mobile host artifacts once per run before executing component suites.
   - Run device preflight checks before starting tests and write structured JSON run reports.
3. **Persistent In-Process Mobile Drivers (`foundation_ui_native`, `foundation_mobile`)**:
   - Wire `foundation_ui_native` mobile drivers into the existing `foundation_mobile` protocol.
   - Connect Android tests to `InProcessAndroidWindowObserver.kt` over a persistent transport instead of repeated `uiautomator dump` invocations.
   - Connect iOS tests to `InProcessWindowObserver.swift` over a persistent transport instead of per-action `XCUITest` mailbox round-trips.

---

## Phase 2: `foundation_browser` Hardening and Determinism

Status: **COMPLETE (merged in PR `#3062`)**.

### File Ownership

- `backends/foundation_browser/src/cdp/mod.rs`
- `backends/foundation_browser/src/cdp/context.rs` (new)
- `backends/foundation_browser/src/cdp/pool.rs` (new)
- `backends/foundation_browser/src/cdp/backend.rs`
- `backends/foundation_browser/src/cdp/launch.rs`
- `backends/foundation_browser/src/cdp/fetch.rs` (new)
- `backends/foundation_browser/src/supervisor.rs`
- `backends/foundation_browser/src/browser.rs`
- `backends/foundation_browser/src/backend.rs`
- `backends/foundation_browser/src/locator.rs`
- `backends/foundation_browser/src/controls.rs`
- `backends/foundation_browser/src/screenshots.rs`
- `backends/foundation_browser/src/error.rs`
- `backends/foundation_browser/src/lib.rs`
- `backends/foundation_browser/tests/` (new integration and contract tests)

### Deliverables

#### 2.1 Single-Occupancy Chromium Pool with Six Mandatory Guards

1. **Single-Occupancy Pool (`ChromiumPool`, `BrowserPoolConfig`)**:
   - Each pooled Chromium process serves at most one active `BrowserContext` at a time.
   - `BrowserPoolConfig` exposes `max_pooled_browsers` (default `2`, conservative for local laptops and CI runners), `max_contexts_per_browser` (default `50`), `acquire_timeout` (default `30s`), and `dispose_timeout` (default `5s`).
   - Do not multiplex concurrent test threads onto one Chromium WebSocket connection.
2. **RAII `BrowserContext` and `CdpBackend::drop` Target Cleanup**:
   - Add `BrowserContext` that calls `Target.createBrowserContext` on acquire and `Target.disposeBrowserContext` in `Drop`.
   - Implement `Drop` on `CdpBackend` to close its page target via `Target.closeTarget`.
   - Dispose contexts on normal exit and on Rust panics. If disposal fails or times out, terminate and evict the pooled process.
3. **Process-Group, Parent-Death Watcher, and Temp Profiles**:
   - Place each launched Chromium process in its own process group (PGID) on Unix.
   - Spawn a lightweight parent-death watcher (or configure OS parent-death signal where available) and register a process-exit drain hook so no pooled Chromium process or temporary profile survives test binary exit.
   - Store all pooled profiles under `std::env::temp_dir()`, never inside `CARGO_MANIFEST_DIR`.
4. **Strict Pool Key and Context Recycling**:
   - Key pooled entries by `(browser, headless, binary_path, normalized_extra_args)`.
   - Recycle a pooled process once its `contexts_served` counter reaches `max_contexts_per_browser`.
   - If `Target.createBrowserContext` fails on a dead or disconnected process, evict that process and relaunch once.
5. **Mandatory `fresh_process()` Opt-Out Rules**:
   - Provide `LaunchConfig::fresh_process(bool)` (default `false` when using the pool; pool refuses to pool when `fresh_process` is `true`).
   - Automatically require a fresh process when `test_profile.is_some()`, `headless == false`, `browser == Browser::Firefox`, or when `extra_args` contains process-wide flags (`--enable-gpu`, `--disable-gpu`, `--force-prefers-color-scheme`, `--ignore-certificate-errors`, `--allow-insecure-localhost`, `--user-data-dir`, `--window-size`).
   - Require `fresh_process()` for tests that read or write the host OS clipboard.
6. **Compile-Time `browserContextId` Scoping**:
   - Require a typed `BrowserContextId` parameter on `Browser.grantPermissions`, `Browser.setPermission`, and `Browser.setDownloadBehavior` helpers so global browser state cannot mutate across contexts.
   - Keep `RpcEngine::subscribe_session` mandatory in `CdpBackend` so CDP events never leak across sessions.

#### 2.2 Strict Hit-Testing, Obstruction Proof, and `evalRetry`

1. **Pre-Click Hit-Test and Visibility Check**:
   - Before clicking a locator target, verify `elementFromPoint(x, y)` hits the target element or one of its descendants.
   - Verify `el.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })` (with fallback when unavailable).
   - Fail fast with a typed `BrowserError::Obstructed` that reports the target selector, click point, and obstructing element selector.
2. **Capture-Phase Trusted Event Proof**:
   - Optionally verify through a one-shot capture-phase listener that the dispatched pointer event reaches the target with `event.isTrusted === true`.
3. **Navigation-Race `evalRetry`**:
   - Retry `Runtime.evaluate` once when CDP returns a transient execution-context-destroyed error (`Cannot find context with specified id` or `Execution context was destroyed`).
   - Make retry count and delay configurable on `EvalRetryConfig` (default: `max_retries = 1`).

#### 2.3 Torn-Screenshot Prevention

- Bracket `Page.captureScreenshot` with a lightweight layout and DOM revision check before and after capture.
- Compare viewport scroll offsets, document dimensions, and reactive frame counter (`globalThis.__primalFrames?.count` or layout revision) before and after the capture.
- Retry up to `ScreenshotLimits::max_stability_retries` (default `2`) if the layout shifts during capture. Return a typed error if the page never stabilizes.

#### 2.4 `foundation_context::Clock` Virtual-Clock Bridge and CDP `Fetch.enable`

1. **Configurable Virtual-Clock Bridge (`BrowserClockMode`, `VirtualClockBridge`)**:
   - Expose `BrowserClockMode::Real` (default) and `BrowserClockMode::Virtual(VirtualClockConfig)` via a builder on `LaunchConfig` (`.clock_mode(...)`) and per-page installation (`Page::install_virtual_clock`).
   - Tests choose the real browser clock or the injected artificial clock per test or session. Never force virtual-clock injection globally.
   - In `BrowserClockMode::Real`, the page runs with native browser `Date`, `performance.now`, `setTimeout`, and `setInterval`.
   - In `BrowserClockMode::Virtual`, install a deterministic clock script via `Page.addScriptToEvaluateOnNewDocument` that overrides `Date`, `performance.now`, `setTimeout`, `clearTimeout`, `setInterval`, and `clearInterval`.
   - Seed initial wall and monotonic time from `ctx.clock().wall_now()` and `ctx.clock().elapsed()`.
   - Provide `sync()` to synchronize browser time with advances made on `foundation_context::Clock` (including `SimulatedClock`), plus `advance(Duration)` and `settle(max_rounds)` (configurable default `16`).
2. **CDP Network Fault Injection and Deferral (`NetworkInterceptor`)**:
   - Enable CDP `Fetch.enable` on the active page session with configurable Uniform Resource Locator (URL) patterns.
   - Support deterministic request handling: fulfill with custom status/headers/body, fail with a CDP `ErrorReason` (such as `Failed`, `TimedOut`, `ConnectionRefused`), or defer a request ticket and release it later in the test.
   - Disable `Fetch.disable` cleanly in `Drop`.

---

## Phase 3: iOS and Android Driver Hardening and On-Demand Diagnostics

Status: **COMPLETE (merged in PR `#3062`)**.

### File Ownership

- `backends/foundation_ui_native/src/infrastructure/testing/ios.rs`
- `backends/foundation_ui_native/src/infrastructure/testing/ios_driver.rs`
- `backends/foundation_ui_native/src/inspect/visual/android_ui.rs`
- `backends/foundation_ui_native/src/inspect/visual/mobile.rs`
- `backends/foundation_mobile/`
- `mobile/ios/` (`InProcessWindowObserver.swift`, `FrameSpan.swift`, UITests config)
- `mobile/android/` (`InProcessAndroidWindowObserver.kt`)

### Deliverables

#### 3.1 iOS Driver Hardening and On-Demand Diagnostics

1. **Stop Xcode's 150 Megabytes (MB) per minute `.xcresult` Disk Leak**:
   - Set `PreferredScreenCaptureFormat=screenshots` and `keepNever` attachment lifetime by default in `.xctestrun` / runner configuration.
   - Add `keep_xcode_attachments: bool` (default `false`) on the iOS runner config for rare manual deep dives.
2. **Bounded On-Demand Failure Diagnostics (`MobileDiagnosticsConfig`)**:
   - On failure or timeout, automatically capture a bounded PNG screenshot and serialized `MobileControlTree` within a configurable timeout (default `10s`).
   - Parse recent simulator `.ips` crash and memory jetsam reports without debug symbols.
   - Capture a bounded `xcrun simctl spawn <udid> log show` slice (configurable max lines and time window).
   - Support optional `video_mode: VideoMode::Off | VideoMode::OnFailure` (default `Off`), deleting recordings for passing runs.
3. **Interaction Reliability Guards**:
   - **KeyboardGuard**: Detect on-screen keyboard overlap before taps, dismiss or aim at the visible strip above the keyboard, and re-verify target bounds.
   - **`aboveModal` Resolution**: Query views rendered above presented modal sheets and pin snapshot depth (configurable, default `62`).
   - **`touchWatch` (`backboardd`)**: Stream simulator `backboardd` logs during synthetic touches and retry cancelled touches up to a configurable limit.
   - **Anti-Fling Swipes**: Use `thenHoldForDuration` hold-before-lift timing on swipes to prevent unintended list momentum.
   - **Typed-Text Read-Back Retry**: Read back field text after typing and retry once when characters drop.
   - **1x1 `CGContext` Occlusion Check**: Verify target visibility through a 1x1 pixel hit/render check before tapping.
   - **`FrameSpan` `CADisplayLink` Traces**: Record frame intervals, scroll offsets, and drag/deceleration state for animation and scroll assertions.

#### 3.2 Android Driver Hardening

1. **Animation Scale Management with RAII Restore**:
   - Save current `window_animation_scale`, `transition_animation_scale`, and `animator_duration_scale` on session start, set them to `0`, and restore them in `Drop`.
2. **Scroll and Tap Guards**:
   - Add `ScrollProgress` early-exit detection when consecutive viewport snapshots show no scroll movement.
   - Reject zero-area or off-screen bounding boxes before dispatching ADB or in-process taps.
3. **Timeout Crash and ANR Diagnostics**:
   - On action timeout or disconnect, capture a bounded `adb logcat` crash and ANR summary into the failure bundle.

---

## Phase 4: Configurable Multi-Device Pool, Reporting, and Quality Gates

Status: **COMPLETE (merged in PR `#3062`)**.

### File Ownership

- `backends/foundation_ci/src/mobile_test.rs`
- `backends/foundation_ci/src/pool.rs` (new)
- `backends/foundation_ci/src/report.rs` (new)
- `ci/mobile-tests.yaml`
- `backends/foundation_ui/examples/component_explorer/tests/` (quality gates and occlusion audits)

### Deliverables

1. **Configurable Multi-Device Resource Pool (`DevicePoolConfig`)**:
   - Expose conservative defaults: `max_simulators` (default `2`), `max_emulators` (default `2`), and `max_browsers` (default `2`).
   - Clean app data containers (`get_app_container` / `pm clear`) between runs and reuse booted devices across test units.
   - Schedule test units with longest-known duration first (`longest_first`) to minimize tail latency across workers.
2. **JUnit XML and HTML Failure Bundles**:
   - Emit JUnit XML alongside streaming JSON reports for CI test summary integration.
   - Emit self-contained HTML failure bundles linking screenshots, control trees, crash summaries, and log slices.
3. **Seeded Failure Mutants and Occlusion Audits**:
   - Add test-only seeded failure mutants to verify that acceptance tests fail when layout, visibility, or interaction invariants break.
   - Run 5-point interior occlusion audits (center plus four inset corners) across interactive controls in component explorer suites.

---

## Phase 5: High-Impact Reliability Guards, Dialogs, and Speedgate

Status: **COMPLETE (pushed on PR `#3072`)**.

### Deliverables

1. **Android Conflict Prevention, APK Hash Skip, and Unrooted Crash Parsers (`foundation_ui_native`)**:
   - Add `check_ui_automation_conflict` to parse `cmd activity get-current-instrumentation` and force-stop conflicting `UiAutomation` holders before launching tests.
   - Add `installed_apk_matches_sha256` comparing `pm path` and Secure Hash Algorithm 256 (SHA-256) checksums so matching Android Packages (APKs) skip reinstalls.
   - Add bounded unrooted `parse_android_dropbox` (`dumpsys dropbox`) and `parse_android_exit_info` (`dumpsys activity exit-info`) parsers for Low Memory Killer Daemon (LMKD) kills, ANRs, and native tombstones.
2. **iOS Dropped-Tap Detection and Stall Diagnostics (`foundation_ui_native`)**:
   - Add `BackboarddTouchWatch` parser detecting `unknown senderID` and `digitizer did disappear ... [pathIndex` lines so silent simulator dropped taps trigger automatic retry.
   - Add `capture_stall_diagnostics` running bounded `sample <pid> 2` stack capture and process lists under configurable timeout and byte caps before restarting a stalled runner.
3. **Browser Dialog Auto-Dismiss, Console Capture, and Password Redaction (`foundation_browser`)**:
   - Subscribe to `Page.javascriptDialogOpening`, buffer dialog events for assertions, and auto-dismiss dialogs so JavaScript (JS) alerts never deadlock CDP calls.
   - Capture `Runtime.consoleAPICalled` error entries alongside `Runtime.exceptionThrown` with `console_errors()` and `clear_console_errors()`.
   - Add opt-in `check_passwords` screenshot guard on `ScreenshotLimits` that detects visible `<input type="password">` overlap before returning a capture.
4. **CI Retry-Failed and Latency Speedgate (`foundation_ci`)**:
   - Add `--retry-failed <report.json>` to read a prior `MobileRunReport` within `timing_history_max_bytes` and run only failed or timed-out steps.
   - Add `StepLatency` statistics (`count`, `mean_ms`, `p50_ms`, `p95_ms`, `max_ms`) and `evaluate_speedgate` comparing against a committed JSON baseline with configurable percentage and absolute millisecond thresholds.

---

## Phase 6: Shared Inspection Index, Scroll Early-Exit, and Browser Wait Hardening

Status: Immediate implementation.

### Deliverables

1. **One-Pass `O(n log n)` DFS `OcclusionIndex` (`foundation_ui_native`)**:
   - Record Depth-First Search (DFS) `(start, end)` intervals and opaque bounding rectangles in one pass per snapshot.
   - Answer point-occlusion queries in `O(log n)` pruned time by checking only later-painted non-descendant nodes (`start > target.end`).
2. **`ScrollProgress` 4-Frame FNV-1a Detector (`foundation_ui_native`)**:
   - Track consecutive 64-bit Fowler-Noll-Vo 1a (FNV-1a) tree hashes with configurable window, repeat, and bounce limits.
   - Stop scrolling early on 3 matching captures (end-of-list) or 4 alternating captures `A, B, A, B` (edge bounce).
3. **Exact Differing-Pixel `ImageMatchStats` (`foundation_ui_native`)**:
   - Report `differing_pixels`, `total_pixels`, and `match_ratio` alongside Structural Similarity Index Measure (SSIM) and Delta-E metrics so single-pixel regressions never hide behind rounded `100.00%`.
4. **Browser Hung-Renderer Detection, RAF Waiters, Accessibility (AX) Stability, and Lazy-Row `reach()` (`foundation_browser`)**:
   - Add configurable `page_silent_after` on `RpcEngineConfig` to distinguish a hung renderer from a missing element.
   - Add in-page `requestAnimationFrame` visibility waiters (`wait_for_visible_raf` and `wait_for_visible_count_raf`) to eliminate repeated host-to-browser CDP round trips.
   - Add `Accessibility.getPartialAXTree` node-identity stability verification that confirms the DOM node stayed mounted before accepting its accessible name.
   - Add lazy-row `Locator::reach` with configurable scroll retries and an `overflow: hidden` clipping ancestor guard.

---

## Phase 7: Desktop Graphical Processing Unit Interface (GPUI) Control Server and Telemetry

Status: Planned.

### Deliverables

1. **In-Process Unix Socket Control Server**:
   - Serve Newline-Delimited JavaScript Object Notation (NDJSON) control commands (`open`, `press`, `type`, `scroll`, `resize`, `layout`, `snapshot`, `trace`, `close`) over a Unix domain socket in the macOS desktop host.
2. **Attached Inspection Mode and Password Masking**:
   - Separate read-only inspection from exercise mode, mask secure fields as `"•••"`, and return `{ applied, presented }` frame revisions.
3. **Frame-Stable Window Snapshots and Luma Traces**:
   - Verify window identity and frame bounds before and after capture, and record bounded grayscale luma traces for scroll and animation regressions.

---

## Phase 8: Mobile Hot Reload, Direct Accessibility Press, and Verification Audits

Status: Planned.

### Deliverables

1. **Incremental Dalvik Executable (DEX) and Native `.so` Hot Reload**:
   - Stream updated `.dex` and `.so` artifacts over `adb shell run-as` into `code_cache/`, verify byte counts, and atomically swap without full APK reinstalls.
2. **Direct Accessibility Press and `dumpsys activity` Diagnostics**:
   - Expose scroll-wake counts and frame revisions in `Activity.dump` and support direct accessibility press dispatch without `uiautomator`.
3. **Deterministic State Walk and Counterexample Shrinking**:
   - Add breadth-first scene walk verification and single-command deletion shrinking to reduce failing event schedules to 1-minimal counterexamples.

