# ColorPicker · Themed component

## Context

The themed ColorPicker presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Theme Color, Color Select](../../../design/explorer-review/reference/light/17-colorpicker.jpg)](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

Light theme. Theme Color, Color Select. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: ColorPicker Themed component

  Rule: The user can keep the committed trigger during preview

    Scenario: Keep the committed trigger during preview
      Given a red swatch preview is active over committed indigo
      When I leave the swatch
      Then the trigger shows indigo throughout
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: Ending a temporary swatch preview restores the committed color

    Scenario: Leave the red preview over committed blue
      Given the preview-enabled application color picker has committed blue
      When I preview red
      Then the trigger shows red
      When I leave the red swatch
      Then the trigger shows blue
      And the committed color stays blue
```
<!-- supplemental-cases-end -->

<a id="scenario-reference-1"></a>

### Field appearance – Framed Color Select

```gherkin
Feature: Framed Color Select

  Rule: Both fields expose a full-width target

    Scenario: Empty field
      Given the second field shows an empty square and Pick a color
      When I click the placeholder
      Then Palette opens without a hexadecimal input
      When I hover over red-500
      Then the preview and input show "#EF4444" while the field stays empty

    Scenario: Size changes
      Given both fields have a trailing ChevronDown
      When I change Medium to Large
      Then both fields grow from 32 to 44 pixels high and retain their carets
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Keep the committed trigger during preview | The trigger shows indigo throughout. |

## Scope

Own the appearance and accessibility needed to keep the committed trigger during preview. The base contract owns value changes and effects.

## Laws

L1. The trigger keeps the committed swatch during hover and after pointer exit.

## Invariants

I1. Only a selection changes the committed color.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

## Field appearance

[Kit light image](../../../design/explorer-review/reference/light/17-colorpicker.jpg) · [Dimensions and states](../checks/04-acceptance/visuals.md)

[See the scenarios for Framed Color Select](#scenario-reference-1).
