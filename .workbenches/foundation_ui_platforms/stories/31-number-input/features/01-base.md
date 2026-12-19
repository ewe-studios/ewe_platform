# NumberInput · Base behavior

## Context

The headless contract lets a caller adjust a quantity within its allowed range. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Default, Disabled, Suffix, Range, Number format, Custom style](../../../design/explorer-review/reference/light/49-numberinput.jpg)](../../../design/explorer-review/reference/light/49-numberinput.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: NumberInput Base behavior

  Rule: The user can clamp the step at the upper bound

    Scenario: Clamp the step at the upper bound
      Given a unit step field has value 9 and maximum 10
      When I request one increment
      Then the value is 10 and exactly one change is recorded

    Scenario: Reject another step at zero
      Given a field has value 1 and minimum 0
      When I decrease twice
      Then the first step sets zero and the second emits no change

    Scenario: Return to the upper bound
      Given the Range draft reads 11 with maximum 10
      When I decrease once
      Then I read 10
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Clamp the step at the upper bound | The value is 10 and exactly one change is recorded. |

## Scope

Own the state and emitted effects needed to clamp the step at the upper bound. The themed component owns drawing and focus appearance.

## Laws

L1. Increment is unavailable at the maximum.

## Invariants

I1. A rejected step emits no value change.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).

[Detailed gallery checks](../checks/04-acceptance/visuals.md)
