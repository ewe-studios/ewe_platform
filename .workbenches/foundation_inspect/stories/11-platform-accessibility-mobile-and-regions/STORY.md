---
status: completed
completed: 2026-12-24
---

# Verify platform accessibility, responsive preferences, mobile extraction, and region mapping

## Context

- **Platform accessibility checks** evaluate keyboard traversal, assistive activation, touch targets, scaling, themes, and reduced motion outside the 62 source rules.
- **Assistive parity** compares authored control metadata against the live platform accessibility or semantics tree.
- **GPUI** is the desktop rendering library for macOS and Linux.
- **Kiri** runs isolated Linux container sessions for desktop testing on macOS hosts.
- **iOS** is the Apple mobile operating system (iOS), governed by the Apple Human Interface Guidelines (HIG).
- **Android** mobile interfaces follow Material Design 3 layout, target, and semantics rules.
- **Mobile extraction** separates source declarations (Level 1), accessibility or semantics trees (Level 2), and rendered screenshots (Level 3).
- **Interaction and performance auditing** records live hit tests, rapid actions, timing, startup, resource use, sustained load, and runtime errors.
- A **region map** defines stable region bounds, kinds, containers, and inspection overlays on an approved comp before asset production.
- **Web Content Accessibility Guidelines (WCAG)** defines web target size, contrast, focus, and motion requirements.
- **Android Debug Bridge (ADB)** and **Cascading Style Sheets (CSS)** support mobile capture and web pixel measurement.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I verify keyboard traversal, focus order, assistive activation, and semantic parity across active platforms.
These platforms include Web, macOS GPUI, Linux GPUI in Kiri, Android, and iOS.
I audit touch target sizes, text scaling, light and dark theme switching, reduced motion, and live interaction performance in each platform's native units.
I extract three-level evidence on mobile surfaces without promoting source declarations to runtime proof.
I also inspect structured region maps for painted material before plate generation.

## Example

I run the platform accessibility suite across a Web page, macOS GPUI, Linux GPUI in Kiri, an Android emulator, and an iOS Simulator.
Keyboard traversal steps through every interactive control in logical order, activates a switch via assistive actions, and compares authored roles against the live platform tree.
Where a Windows host is absent, the run marks Windows verification explicitly deferred.

Next, I run responsive preference and interaction checks on each active platform.
The check verifies 24-by-24 CSS pixel targets on Web, 44-by-44 point targets on iOS, and 48-by-48 density-independent pixel targets on Android.
It switches to dark mode, raises font scale, enables reduced motion, and records 95th-percentile response time and rapid-tap persistence against approved budgets.

Finally, I extract mobile UI trees and screenshots on iOS and Android using explicit device identifiers so lower-level source facts never impersonate runtime proof.
On a comp-led build, I author a region map and run map inspection to mask overlapping code boxes.
I then reclassify painted code regions as plates before asset production.

## Activities and narratives

### Activity 1: Verify keyboard focus, assistive activation, and semantic parity

1. I traverse interactive controls with keyboard navigation and confirm visible focus indicators, logical order, and clean modal escape without traps.
2. I trigger controls through platform assistive actions and verify updated accessibility announcements and states without pointer hover.
3. I compare authored roles, names, and states against the live accessibility tree across Web, macOS GPUI, Linux GPUI via Kiri, Android, and iOS.
4. I return `unknown` when a live tree is unavailable and keep Windows verification explicitly deferred.

### Activity 2: Audit responsive targets, user preferences, and interaction performance

1. I measure touch targets and adjacent spacing in host units using runtime bounds and hit tests across Web, iOS, and Android.
2. I toggle text scaling, light and dark appearances, and reduced-motion preferences while checking for clipping, contrast loss, and motion breaks.
3. I run the seven interaction and performance categories against host budgets and preserve raw timing and reload cache diagnostics.

### Activity 3: Extract mobile evidence levels and inspect structured region maps

1. I capture Level 1 source declarations, Level 2 accessibility or semantics trees, and Level 3 screenshots on iOS and Android without mixing proof claims.
2. I author and inspect structured comp region maps with single coordinate forms, explicit container separation, and fresh comparison sheets.
3. I detect painted material inside code regions and enforce reference-only handling for comp crops.

## Features

- [Keyboard traversal, focus order, and assistive parity](features/01-keyboard-focus-and-assistive-parity.md)
- [Responsive accessibility, user preferences, and interaction checks](features/02-responsive-accessibility-and-preferences.md)
- [Mobile extraction and structured region mapping](features/03-mobile-extraction-and-region-mapping.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Cross-platform accessibility parity | after-feature | Verify keyboard, assistive, and semantic parity tests across Web, GPUI, Android, and iOS. |
| 04 | Specification lock | after-feature | Freeze confirmed features, data models, technical plans, and acceptance tests together. |
| 05 | Mobile extraction and map review | after-story | Prove three-level mobile capture, budget receipts, and painted-region map inspection end-to-end. |
