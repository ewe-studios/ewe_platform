# List — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Select the matching record.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The selected record has the matching identity.

## Invariants

- Selection identifies a record independently of the viewport offset.

## Scenarios

```gherkin
Rule: The selected record has the matching identity

  Scenario: The selected record has the matching identity
    Given The active search shows one matching record and selection is enabled
    When I select the matching record
    Then The selected record has the matching identity
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
