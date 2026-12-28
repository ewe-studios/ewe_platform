# Feature: Host accessibility and isolated input

## Context

**Control discovery** reads visible controls in a named window without changing keyboard focus or window activation.
**Bounds** describe a control's layout rectangle with origin, scale, and coordinate units.
A **hit region** describes the clickable or tappable target area, which can differ from accessibility bounds.
**Semantic mismatch** occurs when authored control metadata disagrees with the platform accessibility tree.
**Isolated input** sends pointer, scroll, or text events to one window using one session pointer without moving the system pointer.
**Foreground activation** brings a window or application to the front and requires explicit session permission.
**GPUI** is the desktop rendering library, and **Kiri** runs isolated Linux container sessions.
**iOS** is the Apple mobile operating system (iOS), and **HTML** is HyperText Markup Language (HTML).
Windows host implementation and live verification stay deferred until a Windows host is active.
See [Story 02](../STORY.md).

## Domain models

- **Control node**: Identified by window name and `node_id` within one discovery snapshot. Stores parent link, author name, computed name, role, actions, states, focus order, and redacted private values. Immutable per discovery query.
- **Geometry record**: Keyed 1-to-1 to a control node (`node_id`). Stores layout bounds, origin, scale factor, units, and a separate hit region. Immutable per discovery query.
- **Semantic mismatch**: Identified by `mismatch_id` for one control node (`node_id`). Records authored declaration and platform accessibility value when they conflict. Immutable after discovery.
- **Action receipt**: Identified by `receipt_id` under one session (`session_id`). Records target, action kind, delivered event count, observed change, and focus preservation. Transitions from dispatched to succeeded, canceled, denied, deferred, or failed.
- **Platform verification status**: Identified by `platform`. Marks Web, macOS desktop, Linux container desktop, Android, and iOS as active, and marks Windows as deferred with a reason.

See [Data models for host accessibility and isolated input](../plans/data-models/02-host-accessibility-and-isolated-input.md).

## Scenarios

```gherkin
Feature: Host accessibility and isolated input

  Rule: Control discovery reads visible controls and redacts private values without changing focus

    Scenario: Discover controls without moving keyboard focus or window activation
      Given an active session connects to a running application with visible controls
      And another control or window already holds focus
      When I discover visible controls in the named window
      Then the session returns parent links, author names, computed names, roles, actions, and states
      And the session reports focus order and active descendants separately
      And keyboard focus, accessibility focus, and the active foreground window do not change

    Scenario: Report bounds separately from hit regions and redact private values
      Given a named window holds a control with a distinct hit region and a private secret input
      And an unrelated window holds typed user content
      When I discover controls in the named window
      Then the session reports bounds with origin, scale, and units separately from the hit region
      And the session redacts the private secret value
      And the report includes no typed content from the unrelated window

  Rule: Discovery compares authored semantics against the platform accessibility tree

    Scenario: Report missing accessible name or mismatched role with both sources
      Given a control declares authored semantics that omit a name or conflict with the platform role
      When I discover controls in the named window
      Then the session reports the semantic mismatch
      And the mismatch includes both the authored declaration and the platform accessibility value

  Rule: Isolated input drives the target window while preserving foreground focus and the system pointer

    Scenario: Send pointer, scroll, and text input without disturbing another window
      Given another application window is active in the foreground
      And the system pointer sits at a recorded screen position
      When I send hover, click, scroll, and text actions to a named control in the test window
      Then the session resolves current window coordinates and delivers each action
      And the action receipt records the target, delivered event count, and observed state change
      And the foreground window and system pointer position remain unchanged

    Scenario: Cancel an active drag and release held buttons cleanly
      Given the session pointer holds a button down during a drag gesture
      And the test window resizes or the caller cancels the drag
      When the session processes the cancellation
      Then the session releases all held pointer buttons
      And the system pointer remains untouched

  Rule: Foreground window activation requires explicit session permission

    Scenario: Deny foreground activation in a non-activating session
      Given an active session omits foreground activation capability
      When I request foreground activation for the target window
      Then the session denies the request with an explicit capability error
      And the foreground window does not change

    Scenario: Allow foreground activation only when explicitly permitted
      Given an isolated test session explicitly enables foreground activation capability
      When I request foreground activation for the test window
      Then the session activates the test window and returns an activation receipt

  Rule: Discovery and isolated input operate across all active target platforms

    Scenario Outline: Execute control discovery and isolated input on each active host
      Given a running application with an active driver session on <platform>
      When I discover named controls and dispatch an isolated control action
      Then the host adapter returns valid controls, bounds, and an observed action receipt
      And no unrelated window loses focus during the run

      Examples:
        | platform |
        | Web (HTML) |
        | macOS desktop (GPUI) |
        | Linux desktop in Kiri containers (GPUI) |
        | Android |
        | iOS |

    Scenario: Windows platform verification remains explicitly deferred
      Given no active Windows host is available in the current verification set
      When I check supported platform verification status
      Then the session and coverage report mark Windows verification as deferred
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Discover controls | Entity | A caller queries visible controls in a named window. | Returns control tree, bounds, hit regions, states, redacted private fields, and semantic mismatches. |
| Dispatch isolated action | Behaviour | A caller sends hover, click, double-click, secondary click, drag, scroll, or typing. | Resolves current control coordinates, injects window-scoped events, waits for change, and returns a receipt. |
| Cancel gesture | Entity | A drag is canceled or the session closes mid-gesture. | Releases held pointer buttons and clears temporary pointer state. |
| Request activation | Entity | A caller asks to bring a window to the foreground. | Grants activation only when session capabilities explicitly allow it; otherwise rejects it. |

## Scope

This feature owns non-focusing control discovery, semantic mismatch reporting, isolated session pointer gestures, and foreground activation gating.
It covers Web (HTML), macOS (GPUI), Linux in Kiri containers (GPUI), Android, and iOS.
It depends on each host's window event loop and platform accessibility provider.
It excludes static source file inspection, rule scoring, and Windows host execution (deferred).

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Control node | Holds parent link, author name, computed accessible name, role, supported actions, and state flags. | Host adapter |
| Geometry record | Holds layout bounds, coordinate origin, scale, units, and separate hit region. | Host adapter |
| Semantic mismatch | Records authored declaration alongside platform accessibility role or name when they disagree. | Shared driver |
| Action receipt | Records requested action, resolved target, delivered event count, and observed state change. | Shared driver |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Conservation | Control discovery reads visible controls and redacts private values without changing focus. |
| L2 | Linkage | Discovery compares authored semantics against the platform accessibility tree. |
| L3 | Conservation | Isolated input drives the target window while preserving foreground focus and the system pointer. |
| L4 | Ordering | Foreground window activation requires explicit session permission. |
| L5 | Linkage | Discovery and isolated input operate across all active target platforms. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Control discovery never changes keyboard focus, accessibility focus, or foreground window order. |
| I2 | Isolated input never moves the physical system pointer or falls back to global input injection. |
| I3 | A sent input event without an observed change or receipt never counts as action success. |
| I4 | Private input values stay redacted and unrelated windows remain unread. |
