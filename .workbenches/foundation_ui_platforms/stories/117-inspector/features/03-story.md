# Feature: Inspector — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Inspector is a window tool. The gallery has no individual Inspector page or dedicated capture.

[Kit source and scope](../research/01-source.md)

### Inspect the size label

Use Command+Option+I on Mac or Control+Shift+I on other desktops with Inspector support.
The same shortcut toggles the tool for the active window.
The following measurements come from the live 953 × 1038 Mac preview.
The [ColorPicker page](../../40-color-picker/features/03-story.md) supplies the target. Its resting image does not show Inspector.

Inspector occupies the rightmost 480 pixels. Its 34-pixel header has a picking button, Inspector and a close cross.
Picking starts active. The rest of the pane starts empty.
Choose the text inside Size: Medium. The picking button turns off. The size menu stays closed.
The pane shows a source link and Copy, the element path, then Origin, Size and Content Size.
The selected label starts at (361, 155) and measures 87 × 17 pixels. Content Size also reads 87 × 17.
The style editors follow these measurements. Rust Styles comes first. JavaScript Object Notation (JSON) Styles follows.
Each editor has its own Reset button at the upper right.

[See the scenarios for An invalid size edit preserves the selected element label](#scenario-reference-1).

Reset restores the original style text. In the observed Kit build, the old alert remains after Reset.
[Issue 2610](https://github.com/ewe-studios/ewe_platform/issues/2610) tracks that reference limitation.
The Rust editor marks unknown methods individually. Recognized methods in the same edit can still change the selected element.
The unchanged-style example above applies to malformed JSON.

<!-- shared-kit-end -->

## Context

This example tracks the selected element and style. Inspector is a desktop window tool. It has no separate Kit gallery registration. Use the desktop inspector on two named controls. Compare a valid edit with invalid JSON text on the second control.

## Scenarios

```gherkin
Feature: Edit only the selected element

  Rule: Selection determines which style the inspector displays

    Scenario: B4 — I switch selection between two named elements
      Given the desktop inspector is open
      When I switch selection between two named elements
      Then the inspector shows the second element and its style

    Scenario: B5 — I submit invalid JSON text
      Given the second element is selected
      When I submit invalid JSON text
      Then the diagnostic appears without changing either element
```

<a id="scenario-reference-1"></a>

### Kit reference – An invalid size edit preserves the selected element label

```gherkin
Rule: An invalid size edit preserves the selected element label
Scenario: Keep the selected size label intact during an invalid edit
  Given I inspect the Size: Medium label
  And I replace the JSON Styles text with an opening brace
  When I type x after the brace
  Then a red alert below the editor reads "key must be a string at line 1 column 2"
  And the label still measures 87 by 17 pixels
  And the Rust Styles editor retains the previous settings
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I switch selection between two named elements | the inspector shows the second element and its style |
| B5 | I submit invalid JSON text | the diagnostic appears without changing either element |

## Scope

The desktop window supplies the named elements. The inspector owns the selection and edit diagnostics.

## Laws

L1. Selection determines which style the inspector displays.

## Invariants

I1. Only a valid edit can change the selected element.
I2. Repeating an observation leaves the selected element and style unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare the selected element with the inspector entry.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
