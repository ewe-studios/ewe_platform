# Research: In-process mobile capture, live streaming, and external adapters

## Question

How should `foundation_inspect` capture mobile control trees, lossless frames, and live observation streams on iOS and Android without requiring external host scripts or operating system (OS) consent dialogs, while still supporting optional out-of-process tools?

## Evidence

### iOS in-process capture and streaming

- A feature-gated Swift library inside the iOS application runs on `@MainActor`.
- It walks active `UIWindow`, `UIView`, and `UIAccessibilityElement` hierarchies directly into `MobileControlTree`.
- `UIGraphicsImageRenderer` with `drawHierarchy(in:afterScreenUpdates:)` captures a lossless Portable Network Graphics (PNG) frame from the same main-thread render pass.
- `CADisplayLink` delivers display-synced callbacks inside the process so throttled observation frames stream without invoking `ReplayKit` or showing a screen-recording consent prompt.
- On iOS 17 and later, `XCUIApplication.performAccessibilityAudit` exposes native OS accessibility diagnostics as an optional signal.

### Android in-process capture and streaming

- A feature-gated Kotlin library inside the Android application runs on the main thread.
- It walks `Window.decorView` and `AccessibilityNodeInfo` directly into `MobileControlTree`.
- `PixelCopy.request(...)` captures a lossless PNG frame from the rendered window surface in step with the tree walk.
- `Choreographer.FrameCallback` delivers vsync-aligned callbacks inside the process so throttled observation frames stream without invoking `MediaProjection` or showing a consent dialog.

### Why visual assertions require lossless PNG

- Story 10 visual assertions run `comp-diff`, Structural Similarity Index Measure (SSIM), International Commission on Illumination L*a*b* (CIELAB) palette diff, and font fingerprinting.
- Lossy video codecs and Motion JPEG (MJPEG) apply chroma subsampling and block quantization.
- Those artifacts distort sub-pixel text edges, shift measured CIELAB colors, and trigger false font or palette failures.
- Separating lossless PNG captures (`assertion_eligible = true`) from live observation frames (`assertion_eligible = false`) prevents silent metric corruption.

### Opt-in out-of-process host adapters

- Some workflows still require out-of-process capture, such as inspecting an unmodified binary or recording a hardware-protected surface.
- Wrapping `xcrun simctl io`, `XCTest` attachment bridge, `pymobiledevice3`, `dadb`/`adb` `screencap`, and `scrcpy-server` as opt-in library adapters behind `foundation_mobile` and `InspectionSession` avoids fragile standalone scripts.
- Explicit Unique Device Identifier (UDID) and Android Debug Bridge (ADB) serial selectors prevent cross-device capture mistakes.

## Doubts and misconceptions resolved

- **Misconception**: Live mobile streaming requires `ReplayKit` on iOS or `MediaProjection` on Android.
  **Resolution**: Those APIs capture system-wide surfaces and force interactive consent dialogs. In-process observation only needs the application's own window, so `CADisplayLink` and `Choreographer.FrameCallback` stream without prompts.
- **Misconception**: A live stream frame can feed Story 10 visual assertions to save one capture step.
  **Resolution**: Live stream frames may be scaled or lossy. Visual assertions must reject them and consume only lossless PNG frames.
- **Misconception**: Supporting external tools means shipping mandatory shell scripts.
  **Resolution**: External tools live as opt-in Rust library adapters behind `foundation_mobile` and `InspectionSession` traits.

## Knowledge gaps and remaining uncertainty

- Android `FLAG_SECURE` windows and hardware-protected video layers can restrict `PixelCopy.request(...)` output; tests must record a typed error rather than silent blank frames.
- `XCUIApplication.performAccessibilityAudit` is unavailable before iOS 17; older simulators must return explicit `unavailable` status.
- Host-side adapters (`xcrun simctl io`, `pymobiledevice3`, `scrcpy-server`) depend on local host tooling; missing tools must return `unknown` with the tool name.

## Decision supported by evidence

Maximize feature-gated in-process Swift (iOS) and Kotlin (Android) libraries for synchronized `MobileControlTree` capture, lossless PNG snapshots, and zero-prompt live frame streaming.
Enforce a strict lossless PNG invariant for all Story 10 visual assertions.
Expose host-side tools only as opt-in library adapters behind `foundation_mobile` and `InspectionSession`.
Schedule Story 12 implementation to begin after Stories 01 through 11 pass verification.

## Questions and answers (Q&A)

| Question | Confirmed owner decision (24 December 2026) |
| --- | --- |
| Should Story 12 prefer in-process libraries or external host scripts? | Maximize feature-gated in-process Swift (iOS) and Kotlin (Android) libraries without external scripts. |
| How should iOS and Android stream live frames without OS consent prompts? | Use `CADisplayLink` on iOS (no `ReplayKit`) and `Choreographer.FrameCallback` on Android (no `MediaProjection`). |
| Can live stream frames or lossy MJPEG frames feed visual assertions? | No. All Story 10 visual assertions must consume lossless PNG frames only; live streams serve observation and state monitoring only. |
| Should iOS 17+ accessibility auditing be included? | Yes, expose optional `XCUIApplication.performAccessibilityAudit` diagnostics on iOS 17+. |
| How should external host tools fit in? | Wrap `xcrun simctl io`, `XCTest` attachment bridge, `pymobiledevice3`, `dadb`/`adb` `screencap`, and `scrcpy-server` as opt-in library adapters behind `foundation_mobile` and `InspectionSession`. |
| When does Story 12 implementation start? | Add Story 12 to the `foundation_inspect` workbench now and start implementation after Stories 01 through 11 are verified. |
| Does Story 12 need a `design/` directory? | No `design/` directory. |
