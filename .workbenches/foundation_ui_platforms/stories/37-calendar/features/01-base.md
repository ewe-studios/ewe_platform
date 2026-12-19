# Calendar · Base behavior

## Context

The headless contract lets a caller select an available calendar day. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/light/11-calendar.jpg)](../../../design/explorer-review/reference/light/11-calendar.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Calendar Base behavior

  Rule: The user can reject disabled weekdays

    Scenario: Reject disabled weekdays
      Given Tuesday 15 December 2026 is selected and Sundays, Wednesdays and Saturdays are disabled
      When I try to select Saturday 19 December
      Then Tuesday stays selected and no change is emitted
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Reject disabled weekdays | Tuesday stays selected and no change is emitted. |

## Scope

Own the state and emitted effects needed to reject disabled weekdays. The themed component owns drawing and focus appearance.

## Laws

L1. A disabled date cannot become selected.

## Invariants

I1. Rejected selection leaves the accepted date intact.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
