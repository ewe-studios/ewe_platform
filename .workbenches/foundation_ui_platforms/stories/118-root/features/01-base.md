# Feature: Root — Base

## Context

This example tracks the window and focus target. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![root in the Kit gallery, 23-dialog-page2 with light theme](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Keep keyboard focus in the active window

  Rule: Keyboard focus stays within the active dialog while open

    Scenario: B1 — I press Tab
      Given a window has no focused control
      When I press Tab
      Then the first available control receives focus

    Scenario: B2 — I press Tab at the last stop in a modal dialog
      Given a dialog has keyboard focus
      When I press Tab at the last stop in a modal dialog
      Then focus stays inside the dialog
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I press Tab | the first available control receives focus |
| B2 | I press Tab at the last stop in a modal dialog | focus stays inside the dialog |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Keyboard focus stays within the active dialog while open.

## Invariants

I1. Keyboard focus stays within the active dialog while open.
I2. Repeating an observation leaves the window and focus target unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
