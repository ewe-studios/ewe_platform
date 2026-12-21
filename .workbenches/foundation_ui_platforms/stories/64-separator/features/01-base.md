# Separator — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Horizontal, Vertical, In Context](../../../design/explorer-review/reference/light/61-separator.jpg)](../../../design/explorer-review/reference/light/61-separator.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Traverse its focusable elements.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Focus moves from Before to After without a stop at the separator.

## Invariants

- The separator preserves the order of the adjacent items.

## Scenarios

```gherkin
Rule: Focus moves from Before to After without a stop at the separator

  Scenario: Focus moves from Before to After without a stop at the separator
    Given A region contains Before, a separator, and After
    When I traverse its focusable elements
    Then Focus moves from Before to After without a stop at the separator
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).

Before and After belong only to this fixture. The gallery values have no actions.
