# Feature: Root — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the open Dialog image for the overlay, foreground panel and dimmed background. The Root story owns the window behavior.

[Related Kit page](../../79-dialog/features/03-story.md) · [Page measurements](../../79-dialog/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![root in the Kit gallery, 23-dialog-page2 with light theme](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

![root in the Kit gallery, 23-dialog-open with dark theme](../../../design/explorer-review/reference/dark/23-dialog-open.jpg)
<!-- shared-kit-end -->

## Context

This example tracks the window and focus target. The window check uses `DialogStory` as its example. Kit has no separate Root registration. Use the dialog as a focus example across two windows. Use Tab and reverse Tab inside a dialog. Check both windows before and after dismissal.

## Scenarios

```gherkin
Feature: Keep keyboard focus in the active window

  Rule: Dismissal restores focus in the originating window

    Scenario: B4 — I change language with a dialog open in one of two windows
      Given the first window has an open dialog
      When I change language with a dialog open in one of two windows
      Then the dialog remains in its original window

    Scenario: B5 — I dismiss that dialog
      Given the dialog remains open after the language change
      When I dismiss that dialog
      Then its trigger receives focus in the same window
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I change language with a dialog open in one of two windows | the dialog remains in its original window |
| B5 | I dismiss that dialog | its trigger receives focus in the same window |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Dismissal restores focus in the originating window.

## Invariants

I1. Keyboard focus stays within the active dialog while open.
I2. Repeating an observation leaves the window and focus target unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
