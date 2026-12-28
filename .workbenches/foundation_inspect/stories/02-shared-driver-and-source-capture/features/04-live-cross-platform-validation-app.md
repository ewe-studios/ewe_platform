# Feature: Live cross-platform validation application

## Context

A **validation application** is a real, runnable application built for each active platform to verify the inspection system end-to-end.
Each active platform runs the same validation scenarios: Web using HyperText Markup Language (HTML), Android, and Apple mobile operating system (iOS).
Desktop runs use GPUI, the desktop rendering library, on macOS and inside Kiri Linux containers.
Windows verification stays deferred until a Windows host is active.
A **passing state** satisfies all evaluated rules.
A **failing state** embeds an intentional defect (such as a skipped heading or em-dash saturation) for live verification.
A **missing-evidence state** omits a required observation (such as numbered heading levels on native views or incomplete separator evidence) to verify `unknown` and `not-applicable` reporting.
A **release build** compiles the validation application without driver support or visible inspection markers.
See [Story 02](../STORY.md).

## Domain models

- **Validation state**: Identified by `(platform, state_name)`. Represents a live `passing`, `failing`, `edited_clear`, or `missing_evidence` view on a real host. Transitions from `failing` to `edited_clear` via isolated session input.
- **Live snapshot pair**: Identified by `pair_id` for one platform and rule settings digest. Links immutable before-edit snapshot A and after-edit snapshot B. Preserves snapshot A unchanged for deterministic replay.
- **Release audit record**: Identified by `audit_id` for one platform release build. Records network tooling request count, open channel count, visible marker count, and normal accessibility status. Transitions from running to passed or failed.

See [Data models for live cross-platform validation application](../plans/data-models/04-live-cross-platform-validation-app.md).

## Scenarios

```gherkin
Feature: Live cross-platform validation application

  Rule: Each supported platform runs a real validation application covering passing, failing, edit, and missing-evidence states

    Scenario Outline: Validate inspection states on each active platform
      Given the validation application is built with driver support and launched with the launch switch on <platform>
      When I connect a private driver session and inspect passing, failing, and missing-evidence views
      Then the session reports valid host capabilities and discovers named controls without focusing them
      And the inspection confirms that passing views pass and failing views report the expected finding
      And missing evidence reports unknown or not-applicable with a reason

      Examples:
        | platform |
        | Web (HTML in browser) |
        | macOS desktop (GPUI) |
        | Linux desktop in Kiri containers (GPUI) |
        | Android |
        | iOS |

    Scenario: Windows validation application run stays deferred
      Given no active Windows host is available for execution
      When I review platform validation coverage
      Then Windows validation status stays marked as deferred with its reason

  Rule: Live edits clear findings while replaying earlier snapshots reproduces original findings

    Scenario: Edit a live failing view and replay the earlier snapshot
      Given the validation application shows a known failing state on an active platform
      And I capture snapshot A and confirm the expected rule finding
      When I trigger a live edit in the validation application through isolated session input to fix the defect
      And I capture snapshot B of the updated application state
      Then evaluating snapshot B clears the finding
      And replaying snapshot A with its original settings reproduces the exact original finding

  Rule: End-to-end validation runs without disturbing foreground windows or the system pointer

    Scenario: Complete live validation while preserving desktop focus and pointer position
      Given an unrelated window is active in the foreground and the system pointer rests at a known position
      When I run end-to-end discovery, isolated input, and snapshot capture against the live validation application
      Then all inspection steps finish with verified action receipts and snapshots
      And the unrelated foreground window and system pointer remain undisturbed

  Rule: Release builds of the validation application emit zero tooling requests or visible markers

    Scenario: Verify release build has no tooling traffic, open channels, or visible test markers
      Given the validation application is built in release mode without driver support
      When I launch and use the release validation application normally
      Then the application emits zero tooling network requests and opens zero driver channels
      And the interface renders zero visible test pointers, overlays, or inspection markers
      And normal platform accessibility continues to operate
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Launch validation application | Behaviour | A test runner starts a driver-enabled or release build on a target platform. | Opens the live validation application with or without a private driver session. |
| Switch validation state | Behaviour | A caller uses isolated session input to select passing, failing, edited, or missing-evidence views. | Updates the live application state and returns an observed action receipt. |
| Capture and evaluate live view | Behaviour | A caller captures a snapshot from the active session and runs rule evaluation. | Produces `pass`, `fail`, `advisory`, `unknown`, or `not-applicable` with host measurements. |
| Replay saved live snapshot | Behaviour | A caller replays an earlier snapshot after a live edit. | Reproduces the original finding using the immutable earlier observations. |
| Audit release build | Behaviour | A caller runs the release build and inspects network, channel, and visual output. | Confirms zero tooling traffic, zero open driver channels, and zero test markers. |

## Scope

This feature owns the cross-platform live validation application scenarios across Web (HTML), macOS (GPUI), Linux in Kiri containers (GPUI), Android, and iOS.
It covers passing, failing, live-edit, replay, missing-evidence, and clean release verification.
It depends on shared driver activation (Feature 01), host accessibility and isolated input (Feature 02), and rule evaluation (Feature 03 and Story 01).
It excludes Windows live runs (deferred) and internal implementation layout of each host app.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Validation state | Represents one of passing, failing, edited-clear, or missing-evidence application states. | Validation application |
| Live snapshot pair | Holds immutable snapshot A (before edit) and snapshot B (after edit) with host metadata and settings. | Rule evaluator |
| Release audit record | Records observed network traffic, open channels, visual overlay absence, and normal accessibility health. | Validation harness |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Linkage | Each supported platform runs a real validation application covering passing, failing, edit, and missing-evidence states. |
| L2 | Freeze | Live edits clear findings while replaying earlier snapshots reproduces original findings. |
| L3 | Conservation | End-to-end validation runs without disturbing foreground windows or the system pointer. |
| L4 | Bound | Release builds of the validation application emit zero tooling requests or visible markers. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Capturing a live edit never mutates or overwrites earlier saved snapshots. |
| I2 | Each active platform runs against a real validation application, never a mocked substitute for its own UI loop. |
| I3 | A release validation build never emits tooling requests, driver channels, or visible test markers. |
| I4 | Browser validation results never substitute for native desktop or mobile validation evidence. |
