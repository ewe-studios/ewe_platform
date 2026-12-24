# Feature: Live mobile frame streaming and out-of-process adapters

## Context

**Live mobile frame streaming** delivers throttled frames from a running iOS or Android application for visual observation and state monitoring.
On **iOS**, the feature-gated Swift library paces frame callbacks with `CADisplayLink` and avoids `ReplayKit` consent prompts.
On **Android**, the feature-gated Kotlin library paces frame callbacks with `Choreographer.FrameCallback` and avoids `MediaProjection` consent dialogs.
**Frames Per Second (FPS)** sets the configurable ceiling for live observation streaming.
**Portable Network Graphics (PNG)** remains mandatory for every visual assertion; live stream frames serve observation only.
**Motion JPEG (MJPEG)** or compressed observation frames never enter Story 10 `comp-diff`, Structural Similarity Index Measure (SSIM), International Commission on Illumination L*a*b* (CIELAB) palette diff, or font fingerprinting.
**Opt-in external adapters** wrap host-side tools behind the shared `foundation_mobile` and `InspectionSession` traits for out-of-process inspection.
Supported host tools include `xcrun simctl io`, `XCTest` attachment bridge, `pymobiledevice3`, `dadb`/`adb` `screencap`, and `scrcpy-server`.
**Unique Device Identifier (UDID)** and **Android Debug Bridge (ADB)** serials select out-of-process targets without ambiguity.
See [Story 12](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| LiveFrameStreamConfig | Configures FPS cap, scale limit, byte cap, and drop-oldest queue depth for live observation streams. | Mobile stream controller |
| LiveStreamFrame | Represents one observation-only frame tagged with sequence number, timestamp, encoding, and `assertion_eligible = false`. | Mobile stream controller |
| ExternalMobileAdapterConfig | Selects one opt-in host adapter, explicit device target, timeouts, and capture mode under `foundation_mobile`. | External adapter bridge |
| AdapterCaptureReceipt | Records adapter kind, target ID, output path, encoding, and typed availability status for an out-of-process capture. | External adapter bridge |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Consent isolation | In-process live frame streaming uses `CADisplayLink` on iOS and `Choreographer.FrameCallback` on Android without `ReplayKit` or `MediaProjection` consent dialogs. |
| L2 | Assertion boundary | Every `LiveStreamFrame` carries `assertion_eligible = false`; visual assertions reject stream frames and require lossless PNG snapshots. |
| L3 | Bounded streaming | Live frame streams enforce configurable FPS caps, byte limits, and drop-oldest backpressure with no hard-coded constants or unbounded buffers. |
| L4 | Trait parity | Opt-in external adapters implement `foundation_mobile` and `InspectionSession` traits, require explicit UDID or ADB serial targets, and return `unknown` when host tools are absent. |

## Scenarios

```gherkin
Feature: Live mobile frame streaming and out-of-process adapters

  Rule: In-process live frame streaming uses CADisplayLink on iOS and Choreographer.FrameCallback on Android without ReplayKit or MediaProjection consent dialogs

    Scenario: Stream throttled observation frames on iOS via CADisplayLink
      Given a running iOS app with in-process inspection enabled and a LiveFrameStreamConfig capped at 10 FPS
      When the session starts live frame streaming
      Then CADisplayLink emits throttled LiveStreamFrame items without invoking ReplayKit or displaying a consent prompt
      And stopping the stream invalidates the CADisplayLink cleanly

    Scenario: Stream throttled observation frames on Android via Choreographer.FrameCallback
      Given a running Android app with in-process inspection enabled and a LiveFrameStreamConfig capped at 10 FPS
      When the session starts live frame streaming
      Then Choreographer.FrameCallback emits throttled LiveStreamFrame items without invoking MediaProjection or displaying a consent dialog
      And stopping the stream removes the frame callback cleanly

  Rule: Every LiveStreamFrame carries assertion_eligible = false; visual assertions reject stream frames and require lossless PNG snapshots

    Scenario: Reject live stream frames in visual assertions while permitting observation
      Given an active live mobile frame stream producing LiveStreamFrame items
      When an observer displays the frames for state monitoring and a caller submits one frame to comp-diff
      Then the observer renders the live stream frame normally
      And comp-diff rejects the frame because assertion_eligible is false and requires a lossless PNG capture

  Rule: Live frame streams enforce configurable FPS caps, byte limits, and drop-oldest backpressure with no hard-coded constants or unbounded buffers

    Scenario: Drop oldest queued observation frame when consumer lags behind producer
      Given a LiveFrameStreamConfig with max_queued_frames set to 2
      When the producer emits 4 frames before the consumer reads the next frame
      Then the stream retains only the 2 newest frames and increments dropped_frame_count by 2

  Rule: Opt-in external adapters implement foundation_mobile and InspectionSession traits, require explicit UDID or ADB serial targets, and return unknown when host tools are absent

    Scenario: Capture out-of-process mobile evidence through opt-in host adapters
      Given an ExternalMobileAdapterConfig selecting xcrun simctl io, XCTest attachment bridge, pymobiledevice3, dadb/adb screencap, or scrcpy-server
      When the caller connects through foundation_mobile and InspectionSession with an explicit UDID or ADB serial
      Then the adapter returns an AdapterCaptureReceipt with lossless PNG output for assertion captures or observation frames for scrcpy-server
      And if the selected host tool is missing, the adapter returns status "unknown" with the missing tool named
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Start live stream | Behaviour | Caller opens a live observation stream with `LiveFrameStreamConfig`. | Registers `CADisplayLink` (iOS) or `Choreographer.FrameCallback` (Android) and emits bounded `LiveStreamFrame` items. |
| Stop live stream | Behaviour | Caller closes the stream or session ends. | Removes platform frame callbacks and flushes queued observation frames. |
| Connect external adapter | Behaviour | Caller opts into an out-of-process tool via `ExternalMobileAdapterConfig`. | Instantiates the matching `foundation_mobile` and `InspectionSession` adapter for the explicit target ID. |

## Scope

This feature owns zero-prompt in-process live frame streaming on iOS and Android, configurable throttling and backpressure, the observation-only frame boundary, and opt-in host-side adapters behind `foundation_mobile` and `InspectionSession`.
It excludes in-process tree traversal details, Story 10 metric algorithms, and mandatory host scripts.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | In-process live streaming never invokes `ReplayKit` on iOS or `MediaProjection` on Android. |
| I2 | Every `LiveStreamFrame` has `assertion_eligible = false` and never feeds visual assertions. |
| I3 | All stream rates, byte caps, and queue depths come from `LiveFrameStreamConfig`, never hard-coded constants. |
| I4 | External adapters remain strictly opt-in and never replace in-process capture as the default path. |
