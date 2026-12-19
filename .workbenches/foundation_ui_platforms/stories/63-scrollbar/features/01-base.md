# Scrollbar — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Options and the scrollable Item list](../../../design/explorer-review/reference/light/59-scrollbar.jpg)](../../../design/explorer-review/reference/light/59-scrollbar.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Drag the vertical thumb to the end.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The last row appears and the horizontal offset stays fixed.

## Invariants

- Moving one thumb preserves the offset on the other axis.

## Scenarios

```gherkin
Rule: The last row appears and the horizontal offset stays fixed

  Scenario: The last row appears and the horizontal offset stays fixed
    Given Both axes overflow and the vertical thumb is at the top
    When I drag the vertical thumb to the end
    Then The last row appears and the horizontal offset stays fixed
```



<a id="scenario-reference-1"></a>

### Verification – Each offset stops at its own limit

```gherkin
Rule: Each offset stops at its own limit

  Scenario: A fitting axis has no travel
    Given five rows measure 10000 by 50 pixels each in an 854 by 1162 pixel frame
    When I scroll down and then right
    Then the first row stays at the same height and moves left
    And no sixth row appears
```

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).

[See the scenarios for Each offset stops at its own limit](#scenario-reference-1).
