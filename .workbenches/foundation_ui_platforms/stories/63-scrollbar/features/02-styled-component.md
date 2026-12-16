# Scrollbar — Styled component

## Context

Check the rendered layout and state.

## Verbs (actions)

- Display the matching thumb on each axis.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Each thumb appears on its own track and represents its own offset.

## Invariants

- Moving one thumb preserves the offset on the other axis.

## Scenarios

```gherkin
Rule: Each thumb appears on its own track and represents its own offset

  Scenario: Each thumb appears on its own track and represents its own offset
    Given A two-axis view has overflowing content
    When I display the matching thumb on each axis
    Then Each thumb appears on its own track and represents its own offset
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

Use the [frame and track measurements](../checks/04-acceptance/visuals.md#list-and-tracks).

```gherkin
Rule: Placement changes the edges without moving the content

  Scenario: Change only the vertical edge
    Given I scroll Wide with TopLeft selected
    When I select TopRight
    Then the vertical track moves right and the horizontal track stays at the top
    And the same row stays at the same position
```
