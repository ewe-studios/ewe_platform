# TimeField · Themed component

## Context

The themed TimeField presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Default, With seconds, 12-hour clock, Disabled, Invalid](../../../design/explorer-review/reference/light/79-timefield.jpg)](../../../design/explorer-review/reference/light/79-timefield.jpg)

Light theme. Default, With seconds, 12-hour clock, Disabled, Invalid. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: TimeField Themed component

  Rule: The user can show focus on the active segment

    Scenario: Show focus on the active segment
      Given the hour segment is focused
      When I move focus to minutes
      Then the focus highlight moves to minutes and the time stays the same
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show focus on the active segment | The focus highlight moves to minutes and the time stays the same. |

## Scope

Own the appearance and accessibility needed to show focus on the active segment. The base contract owns value changes and effects.

## Laws

L1. The focus marker identifies the segment that receives edits.

## Invariants

I1. A focus move preserves the time value.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

Use the [measured Kit sections](../checks/04-acceptance/visuals.md) for the resting state.
Check the selection fill and focus ring after moving focus.
