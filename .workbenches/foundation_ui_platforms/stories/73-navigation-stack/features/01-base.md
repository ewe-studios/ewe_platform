# NavigationStack — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Push Settings.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Settings becomes current and Photos leaves forward history.

## Invariants

- The root stays present after a Back action at the root.

## Scenarios

```gherkin
Rule: Settings becomes current and Photos leaves forward history

  Scenario: Settings becomes current and Photos leaves forward history
    Given The stack contains Home, Notes and Photos with Notes current after going back
    When I push Settings
    Then Settings becomes current and Photos leaves forward history
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
