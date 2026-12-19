# Feature: Root — Styled component

## Context

This example tracks the window and focus target. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![root in the Kit gallery, 23-dialog-page2 with light theme](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

root in the Kit gallery, 23-dialog-page2 with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Keep keyboard focus in the active window

  Rule: The focus indicator belongs to the focused control

    Scenario: B3 — I move focus inside the dialog
      Given a dialog has two keyboard stops
      When I move focus inside the dialog
      Then the focus indicator follows the active dialog control
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I move focus inside the dialog | the focus indicator follows the active dialog control |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The focus indicator belongs to the focused control.

## Invariants

I1. Keyboard focus stays within the active dialog while open.
I2. Repeating an observation leaves the window and focus target unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
