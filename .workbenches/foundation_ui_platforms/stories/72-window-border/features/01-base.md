# WindowBorder — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Drag that corner down and right.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Both dimensions increase.

## Invariants

- A tiled edge has no outer inset.

## Scenarios

```gherkin
Rule: Both dimensions increase

  Scenario: Both dimensions increase
    Given A window has a free bottom-right corner
    When I drag that corner down and right
    Then Both dimensions increase
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
