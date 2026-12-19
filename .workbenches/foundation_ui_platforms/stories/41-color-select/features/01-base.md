# ColorSelect · Base behavior

## Context

The headless contract lets a caller select a color through a framed form field. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![color select in the Kit gallery, 17-colorpicker with light theme](../../../design/explorer-review/reference/light/17-colorpicker.jpg)](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: ColorSelect Base behavior

  Rule: The user can set an empty color value

    Scenario: Set an empty color value
      Given the field has no committed color
      When I select blue from its picker
      Then the field reports blue as its committed value
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Set an empty color value | The field reports blue as its committed value. |

## Scope

Own the state and emitted effects needed to set an empty color value. The themed component owns drawing and focus appearance.

## Laws

L1. Selecting one color updates the field that opened the picker.

## Invariants

I1. A chosen value belongs to its own field.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
