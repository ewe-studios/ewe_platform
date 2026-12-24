---
workbench: foundation_inspect
status: active
stack: [rust, javascript, swift, kotlin]
---

# Inspect the running interface

## Goal and owner

[Capture the current interface, check an edit and replay the earlier evidence](GOAL.md).
The owner assigns the complete inspection workstream to `inspection_owner` on 13 December 2026.
The active session runs on branch `foundation_inspect` in the `.worktrees/foundation_inspect` checkout.
On 22 December 2026, the owner approves [the shared driver plan](stories/01-capture-the-running-interface/plans/shared-driver.md) for macOS, Linux through Kiri containers, Web, and mobile.
The plan defers Windows implementation and verification because no Windows host is active.
The coordinator reviews the evidence against the [approved architecture](../../specifications/runtime-design-checks.md).

## Rust runtime

Valtron (confirmed by the owner on 23 December 2026; use `#[valtron::test]` for asynchronous Rust tests).

## Terms

- An observation records a measured value, unit, target and source.
- A snapshot groups observations from one application state.
- Replay evaluates a recorded snapshot with explicit rule settings.
- A surface is the source or running environment that a rule can inspect.
- A finding reports what the rule detects and the supporting measurements.

## Work order

| Step | Record | Expected result |
| --- | --- | --- |
| 1 | [Capture the running interface](stories/01-capture-the-running-interface/STORY.md) | Identify the selected document or window and preserve its original measurements. |
| 2 | [Observe the open view](stories/01-capture-the-running-interface/features/01-observe-the-open-view.md) | Recheck after an edit. Reproduce the old result from the old snapshot. |
| 3 | [Measurement and replay plan](stories/01-capture-the-running-interface/plans/01-observe-the-open-view.md) | Distinguish complete evidence from absent or partial observations. |
| 4 | [Shared driver plan (approved)](stories/01-capture-the-running-interface/plans/shared-driver.md) | Implement one handler, private requests, explicit activation and platform adapters. |
| 5 | [Story 02: Shared driver, static source, and live validation apps](stories/02-shared-driver-and-source-capture/STORY.md) | Confirm activation, accessibility, isolated input, static source, and live cross-platform validation apps. |
| 6 | [Story 03: In-browser extraction and live probe](stories/03-in-browser-extraction-and-live-probe/STORY.md) | Deliver Content Security Policy (CSP)-safe `SnapshotDom`, natives stash, live probe, visual pass, overlay, and offscreen/live scan. |
| 7 | [Story 04: Text, order, and container structure](stories/04-text-order-and-container-structure/STORY.md) | Implement the four pending text and structure rules plus pilot source completion. |
| 8 | [Story 05: Typography and line layout](stories/05-typography-and-line-layout/STORY.md) | Implement all 15 typography and rendered line-box rules. |
| 9 | [Story 06: Geometry, containment, and hit order](stories/06-geometry-containment-and-hit-order/STORY.md) | Implement all 13 geometry, spacing, overflow, and hit-occlusion rules. |
| 10 | [Story 07: Paint, layers, and visible contrast](stories/07-paint-layers-and-visible-contrast/STORY.md) | Implement all 17 paint, border, shadow, glow, background, and contrast rules. |
| 11 | [Story 08: Motion, load state, and runtime events](stories/08-motion-load-state-and-runtime-events/STORY.md) | Implement all 7 animation, broken-image, script-error, and hidden-at-rest rules. |
| 12 | [Story 09: Design system tokens and drift validation](stories/09-design-tokens-and-drift-validation/STORY.md) | Parse `DESIGN.md` and sidecar tokens and validate the four design-system checks with tolerances. |
| 13 | [Story 10: Image engine, metrics, screenshots, comp diff, and fonts](stories/10-image-engine-metrics-comp-and-fonts/STORY.md) | Deliver raster processing, visual metrics, screenshots, `comp-diff`, hero/plate/source-pixel checks, and font fingerprinting. |
| 14 | [Story 11: Platform accessibility, mobile extraction, and region mapping](stories/11-platform-accessibility-mobile-and-regions/STORY.md) | Verify keyboard order, touch targets, text scaling, theme, reduced motion, mobile extraction, and interaction checks. |
| 15 | [Story 12: In-process mobile observation and live frame streaming](stories/12-in-process-mobile-observation-and-streaming/STORY.md) | Deliver feature-gated iOS and Android in-process capture, zero-prompt live streaming, lossless Portable Network Graphics (PNG) gating, and opt-in host adapters after Stories 01–11 pass verification. |
| 16 | [Rule coverage](coverage.md) | Track each of the 62 source rules, applicable surfaces, evidence and remaining tests. |
| 17 | [Release conditions](RELEASE.md) | Require proof before claiming that a rule works on a host. |

The first two rules cover skipped headings and em dash use. The full catalog remains in scope.
The source definitions set the thresholds and exemptions. Native adaptations require independent evidence.

## Records

Use the [verification record](verification.md) to find existing checks and platform results.
Update [progress](progress.md) and [findings](learnings.md) with each change.
