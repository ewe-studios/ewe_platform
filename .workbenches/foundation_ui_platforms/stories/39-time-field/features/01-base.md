# TimeField · Base behavior

## Context

The headless contract lets a caller edit a time segment without replacing the whole time. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Default, With seconds, 12-hour clock, Disabled, Invalid](../../../design/explorer-review/reference/light/79-timefield.jpg)](../../../design/explorer-review/reference/light/79-timefield.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: TimeField Base behavior

  Rule: The user can step the seconds segment

    Scenario: Step the seconds segment
      Given the time is 09:30:00 and seconds has focus
      When I step up once
      Then the time becomes 09:30:01
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Step the seconds segment | The time becomes 09:30:01. |

## Scope

Own the state and emitted effects needed to step the seconds segment. The themed component owns drawing and focus appearance.

## Laws

L1. A step follows the configured precision of the active field.

## Invariants

I1. A focus move preserves the time value.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
