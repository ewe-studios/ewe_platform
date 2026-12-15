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

- [Reference image 59-scrollbar](../../../design/explorer-review/reference/light/59-scrollbar.jpg)
