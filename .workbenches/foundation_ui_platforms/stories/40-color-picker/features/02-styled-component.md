# ColorPicker · Themed component

## Context

The themed ColorPicker presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: ColorPicker Themed component

  Rule: The user can restore the selected swatch after preview

    Scenario: Restore the selected swatch after preview
      Given a red swatch preview is active over committed blue
      When I leave the swatch
      Then the trigger shows blue again
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Restore the selected swatch after preview | The trigger shows blue again. |

## Scope

Own the appearance and accessibility needed to restore the selected swatch after preview. The base contract owns value changes and effects.

## Laws

L1. The trigger restores the committed swatch after hover ends.

## Invariants

I1. Only a selection changes the committed color.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
