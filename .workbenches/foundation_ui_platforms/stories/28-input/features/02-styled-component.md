# Input · Themed component

## Context

The themed Input presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Default, States, Content type, Alignment heading and description](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)

Light theme. Default, States, Content type, Alignment heading and description. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Input Themed component

  Rule: The user can show a formatted phone value

    Scenario: Show a formatted phone value
      Given the phone mask is active and the raw value is 4155550198
      When I view the field
      Then the displayed value is (415)-555-0198

    Scenario: Compare account actions
      Given both accounts have values
      When I compare the two rows
      Then both rows have Search and Info
      And only the enabled row has Close before Info
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show a formatted phone value | The displayed value is (415)-555-0198. |
| Compare account actions | The disabled account omits Close. |

## Scope

Own the appearance and accessibility for masks, content roles, icons and field groups. The base contract owns value changes and effects.

## Laws

L1. Raw digits retain their input order after formatting.

## Invariants

I1. Formatting preserves the raw value.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
