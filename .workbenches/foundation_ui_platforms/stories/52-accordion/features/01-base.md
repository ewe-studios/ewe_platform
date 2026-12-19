# Accordion — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Default and Custom style in Kit](../../../design/explorer-review/reference/light/02-accordion.jpg)](../../../design/explorer-review/reference/light/02-accordion.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Activate a different enabled section.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- In single mode, opening one answer closes the others in its group.
- In Multiple, opening or closing an answer preserves other answers.

## Invariants

- Opening an item in single mode leaves at most one item open.

## Scenarios

```gherkin
Rule: Only the newly opened answer remains in its group

  Scenario: Only the newly opened answer remains in its group
    Given One section is open and single mode is active
    When I activate a different enabled section
    Then Only the newly opened answer remains in its group
```



```gherkin
Rule: Multiple preserves other open answers

  Scenario: Close one of two answers
    Given accessibility and animation are open in Multiple
    When I activate animation
    Then accessibility stays open and animation closes

Rule: An unavailable header cannot change the group

  Scenario: Skip the unavailable header
    Given the animation header has focus and all Default answers are closed
    When I press Tab
    Then Account Settings receives focus
```

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
