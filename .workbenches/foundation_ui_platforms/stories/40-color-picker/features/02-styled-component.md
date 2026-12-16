# ColorPicker · Themed component

## Context

The themed ColorPicker presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: ColorPicker Themed component

  Rule: The user can keep the committed trigger during preview

    Scenario: Keep the committed trigger during preview
      Given a red swatch preview is active over committed indigo
      When I leave the swatch
      Then the trigger shows indigo throughout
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
