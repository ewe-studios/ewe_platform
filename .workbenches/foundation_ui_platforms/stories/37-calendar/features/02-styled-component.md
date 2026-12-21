# Calendar · Themed component

## Context

The themed Calendar presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/light/11-calendar.jpg)](../../../design/explorer-review/reference/light/11-calendar.jpg)

Light theme. Single month, Multiple months, Disabled dates. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Calendar Themed component

  Rule: The user can show the accepted date in its month

    Scenario: Show the accepted date in its month
      Given Single month shows December 2026 and today is 16 December
      When I select 15 December
      Then only 15 December uses the selected style and 16 December keeps the today marker
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show the accepted date in its month | Only 15 December uses the selected style and 16 December keeps the today marker. |

## Scope

Own the appearance and accessibility needed to show the accepted date in its month. The base contract owns value changes and effects.

## Laws

L1. The selected marker belongs to the date it identifies.

## Invariants

I1. Rejected selection leaves the accepted date intact.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
