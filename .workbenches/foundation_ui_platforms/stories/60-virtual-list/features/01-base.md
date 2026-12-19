# VirtualList — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Dataset, Axis, Top, Row 50, Center 25, Bottom, Visible range and numbered grid](../../../design/explorer-review/reference/light/84-virtuallist.jpg)](../../../design/explorer-review/reference/light/84-virtuallist.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Request row 50.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The visible range includes row 50 and excludes row 1.

## Invariants

- Every visible item belongs to the selected data set.

## Scenarios

```gherkin
Rule: The visible range includes row 50 and excludes row 1

  Scenario: The visible range includes row 50 and excludes row 1
    Given The virtual list contains 5000 rows of height 30 pixels with four pixels between rows
    When I request row 50
    Then The visible range includes row 50 and excludes row 1
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).

Use the [Kit measurements and five grid states](../checks/04-acceptance/visuals.md) and [17 gallery examples](03-story.md#scenarios).
Start at Bottom before requesting row 50. The reported interval excludes its upper bound.
