---
status: completed
completed: 2026-12-24
---

# Connect the shared driver, observe static source, and validate live applications

## Context

- A **driver** accepts inspection requests, operates one application, and returns measured observations.
- A **session** binds one caller to one running application instance and its permitted operations.
- A **handle** identifies one control inside one named window and one view revision.
- A **capability** names an observation or action that the connected host supports.
- A **snapshot** stores immutable observations from one application state or source state.
- **Replay** evaluates a saved snapshot again with explicit rule settings without live input.
- A **validation application** is a real runnable application built for each supported platform to prove inspection behavior.
- A **source surface** is a static HyperText Markup Language (HTML) or Scalable Vector Graphics (SVG) file inspected without a browser.
- **GPUI** is the desktop rendering library for macOS and Linux.
- **Kiri** runs isolated Linux container sessions for desktop testing on macOS hosts.
- **iOS** is the Apple mobile operating system (iOS).

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I connect to one running application across Web (HTML), GPUI on macOS and Linux via Kiri, Android, and iOS.
I inspect controls and send isolated input without disturbing other windows or leaking tooling into release builds.
I inspect static HTML and SVG source files with the same rules.
I validate the inspection tooling against a real live application on each supported platform.

## Example

I build the validation application with the driver enabled and launch it with a private test session.
The session connects over an external private channel and reports its host capabilities before any input arrives.
I also build a release copy without the driver, launch it, and confirm zero tooling requests and zero visible markers.

Next, I ask the active session for controls inside the named validation window.
The session returns control roles, names, states, bounds, hit regions, and semantic mismatches without focusing any control.
I send a click through the isolated session pointer to toggle a failing heading state.
My other foreground window stays active, my system pointer does not move, and an old handle from before the update fails.

Then I inspect a static HTML file and a static SVG file directly without starting a browser.
The static observer reports a skipped heading with its source location and skips an allowed footer jump.
It also counts em dashes, handles entity encodings and separator limits, and returns `unknown` when separator evidence is incomplete.

Finally, I run the validation application on Web, macOS GPUI, Linux GPUI inside Kiri, Android, and iOS.
I capture a failing view, edit the live view to clear the finding, and replay the earlier snapshot.
The fresh capture passes, while the replayed earlier snapshot reproduces the original finding.

## Activities and narratives

### Activity 1: Activate the driver and connect safely

1. I build the validation application without driver support and confirm normal accessibility and zero test traffic.
2. I launch a build that lacks driver support with the launch switch enabled and receive an unavailable error.
3. I build with driver support and launch normally, confirming zero channels, observers, or visible markers start.
4. I launch with both switches active and open one session that reports capabilities through a private channel.
5. I run the same capability and target checks through an in-process channel and confirm identical behavior.
6. I disconnect the session and observe immediate cleanup of handles, subscriptions, and the session pointer.

### Activity 2: Discover controls and send isolated input

1. I query controls in the named validation window and confirm that keyboard focus and window activation stay unchanged.
2. I read bounds, hit regions, redacted private values, and any mismatch between authored and platform semantics.
3. I send hover, click, scroll, drag, and text input through the session pointer while another window stays in front.
4. I try to raise or activate a window without explicit permission and receive a denial.
5. I reuse a handle from another session or an earlier view revision and receive a rejection.

### Activity 3: Observe static HTML and SVG source files

1. I inspect a static HTML file without a browser and record source locations and footer ancestry.
2. I evaluate `skipped-heading` across valid, skipped, footer-transition, and SVG cases with explicit settings.
3. I evaluate `em-dash-overuse` across encoded entities, hyphen rules, and list separators.
4. I receive `unknown` with a clear reason when a scan limit leaves separator evidence incomplete.
5. I receive `not-applicable` with a clear reason when a rule does not apply to SVG or missing native semantics.

### Activity 4: Validate live cross-platform applications

1. I launch the live validation application on Web, macOS GPUI, Linux GPUI in Kiri, Android, and iOS.
2. I inspect known passing states, failing states, and missing-evidence cases on each supported platform.
3. I capture snapshot A of a failing state, perform a live edit through isolated input, and capture snapshot B.
4. I confirm snapshot B clears the finding and replay snapshot A to reproduce the original finding.
5. I run the release build of the validation application and verify zero tooling requests and zero visible markers.

## Features

- [Shared driver activation and transport](features/01-shared-driver-activation-and-transport.md)
- [Host accessibility and isolated input](features/02-host-accessibility-and-isolated-input.md)
- [Static source observation](features/03-static-source-observation.md)
- [Live cross-platform validation application](features/04-live-cross-platform-validation-app.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Cross-platform live validation | after-story | Prove end-to-end inspection, replay, and clean releases across all active hosts. |
