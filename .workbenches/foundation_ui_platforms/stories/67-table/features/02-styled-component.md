# Table — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Default, Bordered](../../../design/explorer-review/reference/light/74-table.jpg)](../../../design/explorer-review/reference/light/74-table.jpg)

Light theme. Default, Bordered. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Display INV004 in the bordered table.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The amount remains aligned with other amounts and the border encloses the cells.

## Invariants

- Each invoice value remains in its original column.

## Scenarios

```gherkin
Rule: The amount remains aligned with other amounts and the border encloses the cells

  Scenario: The amount remains aligned with other amounts and the border encloses the cells
    Given An invoice has a right-aligned amount and a payment method with an explicit line break
    When I display INV004 in the bordered table
    Then The amount remains aligned with other amounts and the border encloses the cells
```

<a id="scenario-reference-1"></a>

### Verification – Restore alternate fills

```gherkin
Rule: Restore alternate fills

  Scenario: Restore alternate fills
    Given Bordered shades INV002, INV004 and INV006
    When I move from Default INV004 to Bordered INV002 and leave
    Then each previous row recovers its original fill
    And no other row changes
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[See the scenarios for Restore alternate fills](#scenario-reference-1).

Compare [the measured light layout and source dimensions](../checks/04-acceptance/visuals.md).
