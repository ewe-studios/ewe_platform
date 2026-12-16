# GroupBox — Styled component

## Context

Use the [five Kit sections](../checks/04-acceptance/check.md) in their source order.

## Verbs (actions)

Compare titles, surfaces, controls and footer positions.

## Scope

Each surface fits its content.

## Laws

Each surface fits its content.

## Invariants

The two profile switches have the same label and independent values.

## Scenarios

```gherkin
Rule: Each surface fits its content

  Scenario: Each surface fits its content
    Given the five groups use a 512 pixel column
    When I compare their surfaces
    Then Default has no inner fill or outline
    And Filled has a background and its footer starts eight pixels below the surface
    And Outlined and Without Title have one-pixel borders
    And Without Title reserves no title space
    And Custom Style has a filled outer group and a two-pixel inner border
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
