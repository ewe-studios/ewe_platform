# DatePicker · Themed component

## Context

The themed DatePicker presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

These scenarios cover the [Foundation application fixture](01-base.md#scenarios).

<!-- story-kit-preview-start -->
[![Light theme. Default, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style heading](../../../design/explorer-review/reference/light/21-datepicker.jpg)](../../../design/explorer-review/reference/light/21-datepicker.jpg)

Light theme. Default, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style heading. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: DatePicker Themed component

  Rule: The user can show incomplete selection

    Scenario: Show incomplete selection
      Given the range draft contains only 29 February 2028
      When I inspect the calendar footer
      Then the first date is marked and Confirm is unavailable
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show incomplete selection | The first date is marked and Confirm is unavailable. |

## Scope

Own the appearance and accessibility needed to show incomplete selection. The base contract owns value changes and effects.

## Laws

L1. Only a complete valid range enables Confirm.

## Invariants

I1. An incomplete draft preserves the accepted range.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
