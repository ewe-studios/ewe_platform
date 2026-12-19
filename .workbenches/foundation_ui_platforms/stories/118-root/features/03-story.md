# Feature: Root — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the open Dialog image for the overlay, foreground panel and dimmed background. The Root story owns the window behavior.

[Related Kit page](../../79-dialog/features/03-story.md) · [Page measurements](../../79-dialog/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![root in the Kit gallery, 23-dialog-page2 with light theme](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

![root in the Kit gallery, 23-dialog-open with dark theme](../../../design/explorer-review/reference/dark/23-dialog-open.jpg)

### Window alignment and nested dialogs

Use the [open dark example](../../../design/explorer-review/reference/dark/23-dialog-open.jpg) for the active layer.
The 1141 × 1399 image places Basic Dialog at x 347–794 and y 140–462.
Its horizontal center follows the whole window, including the sidebar.
The gallery behind it dims. The close cross centers near (774, 161).
The name field has the initial focus ring. Please select follows it. Date of Birth comes last.
Each control spans x 364–777. The rows start at y 262, 306 and 350.
The muted footer starts at y 398. Open Other Dialog sits at the left.
Cancel and the primary Confirm button share the right edge with an eight-pixel gap.

[See the scenarios for Closing the top dialog returns control to the dialog below](#scenario-reference-1).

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

<a id="scenario-reference-1"></a>

### Kit reference – Closing the top dialog returns control to the dialog below

```gherkin
Rule: Closing the top dialog returns control to the dialog below
Scenario: Keep the first dialog under the second
  Given Basic Dialog contains a name I entered
  When I choose Open Other Dialog
  Then Other Dialog appears above Basic Dialog
  And its body reads "This is another dialog."

Scenario: Return to the first dialog
  Given Other Dialog covers Basic Dialog
  When I dismiss the upper dialog
  Then Basic Dialog still shows the entered name
  And the gallery remains behind the dim layer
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
