# GridLayout — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Switch One column on.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The cards appear in one column within the available width.

## Invariants

- Cards occupy distinct cells when collision prevention is enabled.

## Scenarios

```gherkin
Rule: The cards appear in one column within the available width

  Scenario: The cards appear in one column within the available width
    Given The dashboard has two columns and separate cards
    When I switch One column on
    Then The cards appear in one column within the available width
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 31-gridlayout](../../../design/explorer-review/reference/light/31-gridlayout.jpg)
