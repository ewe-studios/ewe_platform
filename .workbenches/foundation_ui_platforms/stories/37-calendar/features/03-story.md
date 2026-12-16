# Calendar · Gallery story

## Context

The Kit registers [CalendarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L77) for Calendar. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Calendar Gallery story

  Rule: The user can navigate the three-month calendar

    Scenario: Navigate the three-month calendar
      Given the Multiple months example starts at December 2026 and clips February 2027
      When I scroll horizontally to February 2027
      Then February 2027 fits inside the viewport and the other examples keep their positions
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Navigate the three-month calendar | February 2027 fits inside the viewport and the other examples keep their positions. |

## Scope

Own the example setup and observation needed to navigate the three-month calendar. The base and themed features own reusable behavior.

## Laws

L1. Selecting a day in one example preserves the others.

## Invariants

I1. Rejected selection leaves the accepted date intact.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Calendar navigation | Place ChevronLeft and ChevronRight on the month navigation controls. Reverse them for right-to-left layout. Preserve disabled dates separately from navigation. |

### Light · Single month, Multiple months, Disabled dates

[![Light · Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/light/11-calendar.jpg)](../../../design/explorer-review/reference/light/11-calendar.jpg)

### Dark · Single month, Multiple months, Disabled dates

[![Dark · Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/dark/11-calendar.jpg)](../../../design/explorer-review/reference/dark/11-calendar.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [39 examples](../checks/04-acceptance/gallery.feature) and [measured visual checks](../checks/04-acceptance/visuals.md).
Run each case in Local and signed in-process Server modes. Verification remains open.
The earlier four-section results use a different fixture.

| Order | Heading | Description | Initial months |
| --- | --- | --- | --- |
| 1 | Single month | Single-date selection. | December 2026 |
| 2 | Multiple months | Three months shown together. | December 2026, January 2027, February 2027 |
| 3 | Disabled dates | Recurring unavailable weekdays. | December 2026 |
