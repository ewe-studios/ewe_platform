# ColorPicker · Base behavior

## Context

The headless contract lets a caller preview a color and commit it only by choosing it. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: ColorPicker Base behavior

  Rule: The user can separate hover from selection

    Scenario: Separate hover from selection
      Given blue is committed and red is the hover preview
      When I move away from red
      Then the committed color remains blue
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Separate hover from selection | The committed color remains blue. |

## Scope

Own the state and emitted effects needed to separate hover from selection. The themed component owns drawing and focus appearance.

## Laws

L1. Hover changes the preview without committing a color.

## Invariants

I1. Only a selection changes the committed color.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
