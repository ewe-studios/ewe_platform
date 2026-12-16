# DatePicker · Themed component

## Context

The themed DatePicker presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: DatePicker Themed component

  Rule: The user can show incomplete selection

    Scenario: Show incomplete selection
      Given the range draft contains only 29 February 2028
      When I inspect the open calendar
      Then the calendar marks the first date and the field keeps its prompt
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show incomplete selection | The calendar marks the first date and the field keeps its prompt. |

## Scope

Own the appearance and accessibility needed to show incomplete selection. The base contract owns value changes and effects.

## Laws

L1. The picker stays open for the second date. The field shows both dates when the picker closes.

## Invariants

I1. An incomplete draft preserves the accepted range.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
