# Feature: Keyboard traversal, focus order, and assistive parity

## Context

**Platform accessibility checks** operate independently of the 62 source catalog rules and verify live interaction semantics on each running host.
**Keyboard traversal** moves input focus sequentially across interactive controls without skipping reachable controls or creating focus traps.
**Focus order** defines the logical sequence of focus stops across sections, dialogs, and restored return targets.
**Assistive activation** invokes a control through platform screen-reader or accessibility actions rather than physical pointer coordinates.
**Semantic parity** verifies that authored names, roles, and states match the runtime accessibility tree exposed by the platform.
**GPUI** is the desktop rendering library for macOS and Linux, and **Kiri** runs isolated Linux container sessions.
**iOS** is the Apple mobile operating system (iOS), and **HyperText Markup Language (HTML)** defines Web user interfaces.
Windows host execution stays explicitly deferred until an active Windows host joins verification.
See [Story 11](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| Traversal sequence | Records ordered keyboard focus stops, visible focus indicator checks, trap detection, and focus restoration target. | Accessibility runner |
| Assistive activation record | Captures screen-reader or accessibility action invoked, initial state, resulting state, and announcement text. | Accessibility runner |
| Semantic parity finding | Compares authored role, name, and state values against live platform accessibility tree values for one control. | Parity evaluator |
| Platform accessibility run | Binds one test session, host platform, container or device environment, capabilities, and explicit result or deferral status. | Accessibility runner |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | Keyboard traversal reaches every interactive control in logical focus order with visible focus indicators and zero keyboard traps. |
| L2 | Completeness | Assistive activation invokes interactive controls and updates state announcements across active platforms without pointer-only dependencies. |
| L3 | Linkage | Authored accessibility names, roles, and states match the runtime platform accessibility tree, or report mismatches with both sources. |
| L4 | Bound | Platform checks run across Web, macOS GPUI, Linux GPUI in Kiri, Android, and iOS, return `unknown` when runtime evidence is missing, and keep Windows deferred. |

## Scenarios

```gherkin
Feature: Keyboard traversal, focus order, and assistive parity

  Rule: Keyboard traversal reaches every interactive control in logical focus order with visible focus indicators and zero keyboard traps

    Scenario: Traverse interactive controls in logical order with visible focus rings
      Given a running validation interface containing navigation links, form inputs, and action buttons
      When I drive sequential Tab and directional keyboard navigation through the active window
      Then focus visits every interactive control in reading order with a visible focus indicator
      And non-interactive decorative elements do not intercept keyboard focus stops

    Scenario: Contain dialog focus cleanly and restore focus on escape or dismissal
      Given an active modal dialog or sheet opened from a trigger button
      When I traverse inside the modal and then press Escape or invoke platform Back dismissal
      Then keyboard traversal stays contained inside the modal until dismissed and never enters a permanent trap
      And dismissal returns keyboard focus directly to the original trigger control

  Rule: Assistive activation invokes interactive controls and updates state announcements across active platforms without pointer-only dependencies

    Scenario: Activate controls and toggle states through assistive actions without pointer hover
      Given an interactive switch, button, or custom control exposed to platform assistive technology
      When I invoke the primary assistive action without sending pointer hover or mouse-only events
      Then the control executes its primary action and updates its live accessibility state
      And the assistive announcement reflects the new value or checked state cleanly

  Rule: Authored accessibility names, roles, and states match the runtime platform accessibility tree, or report mismatches with both sources

    Scenario: Detect missing accessible names or conflicting roles between authored declarations and the platform tree
      Given a control whose authored semantics omit a label or declare a role that disagrees with the platform tree
      When the parity evaluator inspects both authored metadata and the live accessibility tree
      Then it reports a semantic parity finding showing both the authored value and the platform tree value
      And controls with matching authored and platform names, roles, and states pass parity

  Rule: Platform checks run across Web, macOS GPUI, Linux GPUI in Kiri, Android, and iOS, return unknown when runtime evidence is missing, and keep Windows deferred

    Scenario Outline: Execute keyboard, assistive, and parity checks on each active platform
      Given an active driver session connected to a live application on <platform>
      When I run keyboard traversal, assistive activation, and authored-vs-platform parity checks
      Then the runner collects live tree observations and receipts for <platform>
      And unrelated desktop or device windows stay undisturbed

      Examples:
        | platform |
        | Web (HTML) |
        | macOS desktop (GPUI) |
        | Linux desktop in Kiri containers (GPUI) |
        | Android |
        | iOS |

    Scenario: Return unknown on unavailable runtime trees and report Windows as deferred
      Given an inspection run where a simulator, Kiri socket, or live accessibility tree is unavailable
      And a verification status query covering Windows support
      When the runner evaluates missing runtime evidence and platform status
      Then missing tree observations return status "unknown" with an explicit reason instead of "pass"
      And Windows accessibility verification reports explicitly as deferred
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Traverse focus | Behaviour | A check sends sequential keyboard navigation commands. | Records focus stop order, indicator visibility, modal containment, and trap status. |
| Activate via assistive | Behaviour | A check invokes a platform accessibility action on a target. | Triggers the control without pointer hover and captures state and announcement updates. |
| Compare semantic parity | Entity | A check reads authored declarations and live platform tree nodes. | Pairs authored and platform roles, names, and states and flags mismatches. |

## Scope

This feature owns live keyboard traversal, focus order, assistive activation, and authored-vs-platform semantic parity across active platforms.
It operates outside the 62 source catalog rules and builds on the shared driver sessions defined in Story 02.
It excludes static HTML heading-skip rules, visual pixel metrics, and Windows host execution (deferred).

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Keyboard traversal never passes when a modal traps focus or skips reachable interactive controls. |
| I2 | A semantic parity finding always displays both the authored declaration and the live platform value. |
| I3 | Unavailable simulators, containers, or accessibility trees always yield `unknown`, never `pass`. |
| I4 | Windows platform checks remain explicitly marked deferred until an active Windows host is verified. |
