---
status: completed
completed: 2026-12-24
---

# In-process mobile observation and live frame streaming

## Context

- **In-process mobile observation** embeds feature-gated inspection libraries inside iOS and Android applications so capture runs without external host scripts.
- **iOS** is the Apple mobile operating system (OS), inspected in process through a feature-gated Swift library on `@MainActor`.
- **Android** is the Google mobile OS, inspected in process through a feature-gated Kotlin library on the application main thread.
- **`MobileControlTree`** is the normalized runtime hierarchy of native views, roles, labels, bounds, and states captured on iOS or Android.
- **Portable Network Graphics (PNG)** is the lossless raster image format required for every visual assertion frame.
- **Lossless PNG invariant** requires all visual assertions to consume lossless PNG frames and reject lossy video or Motion JPEG (MJPEG) frames.
- **Live frame streaming** sends throttled rendered frames from the running application for visual observation and state monitoring without OS screen-recording prompts.
- **Structural Similarity Index Measure (SSIM)** and **International Commission on Illumination L*a*b* (CIELAB)** measure pixel structure and color palette drift in Story 10 visual assertions.
- **Opt-in external adapters** wrap host-side tools behind the shared `foundation_mobile` and `InspectionSession` traits for out-of-process inspection when needed.
- **Unique Device Identifier (UDID)** and **Android Debug Bridge (ADB)** serials disambiguate out-of-process mobile targets.
- **Simplified Technical English (STE)** is the writing standard for all workbench documents.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I inspect live iOS and Android applications in process without external host scripts or OS recording consent dialogs.
I capture a synchronized `MobileControlTree` and lossless PNG frame on each mobile platform from the same render pass.
I stream throttled live frames for visual observation while enforcing the lossless PNG invariant for every visual assertion.
I also attach opt-in out-of-process adapters through the same `foundation_mobile` and `InspectionSession` traits when host tooling is required.

## Example

I enable the in-process inspection feature flag in an iOS Swift application and an Android Kotlin application.
On iOS, the library walks the active `UIWindow`, `UIView`, and `UIAccessibilityElement` hierarchy on `@MainActor`.
It captures a synchronized lossless PNG frame through `UIGraphicsImageRenderer` with `drawHierarchy(in:afterScreenUpdates:)`.
On iOS 17 and later, it also runs optional `XCUIApplication.performAccessibilityAudit` diagnostics.

On Android, the library walks `Window.decorView` and `AccessibilityNodeInfo` on the main thread.
It captures a synchronized lossless PNG frame through `PixelCopy.request(...)`.
Both platforms pass only lossless PNG frames into Story 10 `comp-diff`, SSIM, CIELAB palette diff, and font fingerprinting checks.

While the application runs, I start a throttled live frame stream using `CADisplayLink` on iOS and `Choreographer.FrameCallback` on Android.
Neither platform displays a `ReplayKit` or `MediaProjection` consent dialog.
When I need out-of-process capture, I enable an opt-in adapter such as `xcrun simctl io`, `XCTest` attachment bridge, `pymobiledevice3`, `dadb`/`adb` `screencap`, or `scrcpy-server` behind `InspectionSession`.

## Activities and narratives

### Activity 1: Capture synchronized in-process mobile trees and lossless PNG frames

1. I walk the active iOS `UIWindow`, `UIView`, and `UIAccessibilityElement` hierarchy on `@MainActor` into `MobileControlTree`.
2. I capture a synchronized lossless PNG frame on iOS through `UIGraphicsImageRenderer` using `drawHierarchy(in:afterScreenUpdates:)`.
3. I walk the Android `Window.decorView` and `AccessibilityNodeInfo` hierarchy on the main thread into `MobileControlTree`.
4. I capture a synchronized lossless PNG frame on Android through `PixelCopy.request(...)`.
5. I collect optional `XCUIApplication.performAccessibilityAudit` diagnostics on iOS 17 and later.
6. I route only lossless PNG frames to Story 10 visual assertions.

### Activity 2: Stream live mobile frames and connect opt-in host adapters

1. I stream throttled observation frames through `CADisplayLink` on iOS without `ReplayKit` consent prompts.
2. I stream throttled observation frames through `Choreographer.FrameCallback` on Android without `MediaProjection` consent dialogs.
3. I reject any live stream frame or lossy video or MJPEG frame that enters a visual assertion pipeline.
4. I connect opt-in external tooling adapters (`xcrun simctl io`, `XCTest` attachment bridge, `pymobiledevice3`, `dadb`/`adb` `screencap`, `scrcpy-server`) behind `foundation_mobile` and `InspectionSession` traits.

## Features

- [In-process mobile tree and lossless frame capture](features/01-in-process-mobile-capture.md)
- [Live mobile frame streaming and out-of-process adapters](features/02-live-mobile-frame-streaming-and-adapters.md)

## Research

- [In-process mobile capture, live streaming, and external adapters](research/mobile-capture-and-streaming.md)

## Schedule

Implementation of Story 12 begins after Stories 01 through 11 pass verification.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for the Story 12 research note before technical planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and STE rules across all Story 12 files. |
| 03 | Lossless PNG invariant check | after-feature | Verify that visual assertions accept only lossless PNG frames and reject stream frames. |
| 04 | Specification lock | after-feature | Freeze confirmed features, data models, technical plans, and acceptance tests together. |
| 05 | Mobile in-process and adapter review | after-story | Prove synchronized capture, zero-prompt streaming, and opt-in host adapters on iOS and Android. |
