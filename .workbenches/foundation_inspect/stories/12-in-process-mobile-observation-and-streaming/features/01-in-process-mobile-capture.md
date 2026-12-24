# Feature: In-process mobile tree and lossless frame capture

## Context

**In-process mobile capture** embeds a feature-gated Swift library in iOS apps and a feature-gated Kotlin library in Android apps.
Both libraries run inside the application process and require no external host scripts.
**`MobileControlTree`** stores the live native view and accessibility hierarchy with roles, labels, bounds, and states.
**Portable Network Graphics (PNG)** is the lossless raster image format used for synchronized visual snapshots.
**iOS** capture runs on `@MainActor`, walks active `UIWindow`, `UIView`, and `UIAccessibilityElement` nodes, and renders PNG bytes via `UIGraphicsImageRenderer` with `drawHierarchy(in:afterScreenUpdates:)`.
**Android** capture runs on the main thread, walks `Window.decorView` and `AccessibilityNodeInfo`, and renders PNG bytes via `PixelCopy.request(...)`.
**`XCUIApplication.performAccessibilityAudit`** provides optional operating system (OS) accessibility diagnostics on iOS 17 and later.
**Structural Similarity Index Measure (SSIM)** and **International Commission on Illumination L*a*b* (CIELAB)** power Story 10 visual assertions alongside `comp-diff` and font fingerprinting.
**Motion JPEG (MJPEG)** and lossy video codecs introduce sub-pixel edge and color palette defects and cannot feed visual assertions.
See [Story 12](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| InProcessMobileSession | Manages feature-gated activation, main-thread execution, and capture configuration for one running mobile app. | Mobile runtime inspector |
| MobileControlTree | Captures one synchronized snapshot of native iOS or Android view and accessibility nodes. | Mobile runtime inspector |
| SynchronizedLosslessFrame | Stores lossless PNG frame metadata, dimensions, digest, and tree pairing identifier from one render pass. | Mobile runtime inspector |
| IosAccessibilityAuditDiagnostic | Records one optional iOS 17+ `performAccessibilityAudit` issue or explicit version unavailability. | iOS accessibility bridge |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Synchronization | Every in-process capture pairs one `MobileControlTree` with one lossless PNG frame from the same main-thread render pass. |
| L2 | Isolation | In-process iOS and Android capture libraries stay feature-gated so release builds exclude inspection code and require no external host scripts. |
| L3 | Lossless invariant | All Story 10 visual assertions (`comp-diff`, SSIM, CIELAB palette diff, font fingerprinting) consume only lossless PNG frames and reject lossy video or MJPEG frames. |
| L4 | Availability | Optional iOS `XCUIApplication.performAccessibilityAudit` diagnostics run only on iOS 17 and later and report explicit `unavailable` status on older versions. |

## Scenarios

```gherkin
Feature: In-process mobile tree and lossless frame capture

  Rule: Every in-process capture pairs one MobileControlTree with one lossless PNG frame from the same main-thread render pass

    Scenario: Capture synchronized tree and lossless PNG on iOS
      Given a running iOS app with the in-process Swift inspection feature enabled
      When the session requests a synchronized capture on @MainActor
      Then the Swift library walks active UIWindow, UIView, and UIAccessibilityElement nodes into MobileControlTree
      And UIGraphicsImageRenderer captures a lossless PNG via drawHierarchy(in:afterScreenUpdates:) with the same capture_id

    Scenario: Capture synchronized tree and lossless PNG on Android
      Given a running Android app with the in-process Kotlin inspection feature enabled
      When the session requests a synchronized capture on the main thread
      Then the Kotlin library walks Window.decorView and AccessibilityNodeInfo into MobileControlTree
      And PixelCopy.request(...) captures a lossless PNG with the same capture_id

  Rule: In-process iOS and Android capture libraries stay feature-gated so release builds exclude inspection code and require no external host scripts

    Scenario: Keep in-process inspection inactive when feature flag is disabled
      Given an iOS or Android build compiled without the in-process inspection feature flag
      When the application starts and handles normal user input
      Then no inspection bridge initializes and no external host script runs

  Rule: All Story 10 visual assertions consume only lossless PNG frames and reject lossy video or MJPEG frames

    Scenario: Accept lossless PNG frame and reject lossy frame in visual assertions
      Given a SynchronizedLosslessFrame with PNG encoding and a separate lossy MJPEG frame
      When Story 10 runs comp-diff, SSIM, CIELAB palette diff, or font fingerprinting
      Then the assertion accepts the lossless PNG frame
      And the assertion rejects the lossy MJPEG frame with an explicit encoding error

  Rule: Optional iOS XCUIApplication.performAccessibilityAudit diagnostics run only on iOS 17 and later and report explicit unavailable status on older versions

    Scenario: Collect iOS accessibility audit diagnostics on iOS 17+ and report unavailability on iOS 16
      Given an iOS 17+ test session and an iOS 16 test session
      When each session requests optional performAccessibilityAudit diagnostics
      Then the iOS 17+ session returns structured accessibility audit findings
      And the iOS 16 session returns status "unavailable" without failing the capture
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Capture iOS snapshot | Behaviour | Caller requests an in-process iOS capture. | Walks `UIWindow`/`UIView`/`UIAccessibilityElement` on `@MainActor` and renders lossless PNG via `UIGraphicsImageRenderer`. |
| Capture Android snapshot | Behaviour | Caller requests an in-process Android capture. | Walks `Window.decorView`/`AccessibilityNodeInfo` on the main thread and renders lossless PNG via `PixelCopy.request(...)`. |
| Validate lossless frame | Behaviour | Story 10 visual assertion receives a frame. | Verifies lossless PNG provenance and rejects lossy video or MJPEG inputs. |
| Run iOS accessibility audit | Behaviour | Caller enables optional iOS 17+ audit diagnostics. | Invokes `XCUIApplication.performAccessibilityAudit` on iOS 17+ or records `unavailable` on older iOS. |

## Scope

This feature owns feature-gated in-process tree and lossless PNG capture on iOS (Swift) and Android (Kotlin), the lossless PNG assertion gate, and optional iOS 17+ `performAccessibilityAudit` diagnostics.
It excludes live frame streaming, opt-in host-side adapters, and Story 10 pixel-metric formulas.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Tree traversal and PNG capture always share one `capture_id` from the same main-thread render pass. |
| I2 | Visual assertions never accept lossy video, MJPEG, or downsampled observation stream frames. |
| I3 | Feature-gated inspection code never ships in release binaries when the feature flag is off. |
| I4 | Platform unavailability (such as iOS versions below 17) returns an explicit typed status rather than a silent fallback. |
