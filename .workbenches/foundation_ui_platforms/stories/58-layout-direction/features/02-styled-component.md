# LayoutDirection — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Direction, Arabic Form](../../../design/explorer-review/reference/light/40-layout-direction.jpg)](../../../design/explorer-review/reference/light/40-layout-direction.jpg)

Light theme. Direction, Arabic Form. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Change from left-to-right to right-to-left.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Start padding moves to the right and the chevron points left.

## Invariants

- Direction changes preserve the original field values.

## Scenarios

```gherkin
Rule: Start padding moves to the right and the chevron points left

  Scenario: Start padding moves to the right and the chevron points left
    Given Search sits inside the left edge and التالي uses ChevronRight
    When I change from left-to-right to right-to-left
    Then Search moves inside the right edge and التالي uses ChevronLeft
    And the tabs, notifications row and three actions reverse their horizontal order
    And the 560-pixel column keeps the same width
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Measured light layout](../checks/04-acceptance/visuals.md)
