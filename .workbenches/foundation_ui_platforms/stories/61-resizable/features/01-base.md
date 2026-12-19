# Resizable — Base

## Context

Use a separate two-pane fixture without a window. The gallery uses different ranges.



<!-- story-kit-preview-start -->
[![Light theme. Nested Panels, Growing Panel](../../../design/explorer-review/reference/light/57-resizable.jpg)](../../../design/explorer-review/reference/light/57-resizable.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Drag the divider until the first pane would be smaller than its minimum.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The first pane stops at 100 pixels.

## Invariants

- The divider preserves each pane’s configured minimum.

## Scenarios

```gherkin
Rule: The first pane stops at 100 pixels

  Scenario: The first pane stops at 100 pixels
    Given Two panes start at 200 pixels and the first has a 100 pixel minimum
    When I drag the divider until the first pane would be smaller than its minimum
    Then The first pane stops at 100 pixels
    And the second pane receives the remaining 300 pixels
```



<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: A programmatic resize applies the requested right pane width

    Scenario: Compact the right pane to 80 pixels
      Given the programmatic split has two 200 pixel panes and permits an 80 pixel right pane
      When I choose "Compact right → 80"
      Then the right pane measures 80 pixels
```
<!-- supplemental-cases-end -->

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
