# Empty — Styled component

## Context

The header groups media, title and description. Optional actions follow the header.

<!-- story-kit-preview-start -->
[![Light theme. Default, Outline, Background, Avatar heading and description](../../../design/explorer-review/reference/light/29-empty.jpg)](../../../design/explorer-review/reference/light/29-empty.jpg)

Light theme. Default, Outline, Background, Avatar heading and description. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

Read the text below 还没有共享文件. Read Minimal.

## Scope

Use the [19 gallery cases](03-story.md#scenarios) for exact text and actions.

## Laws

- L1. The constrained description wraps above the action. Minimal reserves no media or action space.

## Invariants

- I1. A search never changes the project in Default.

## Scenarios

```gherkin
Feature: Empty — Styled component
  Rule: Each example keeps its own state
    Scenario: Read the narrow panel
      Given I open Empty with Archive in Search
      When I read the text below 还没有共享文件
      Then the full description wraps above 添加文件…

    Scenario: Omit optional parts
      Given I open Empty with Archive in Search
      When I read Minimal
      Then No recent activity sits above New activity will appear here. without an icon or action
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Gallery checks for retained outcomes

  Rule: The narrow empty search keeps its recovery action readable

    Scenario: Clear an empty result at the supported narrow width
      Given the Empty search panel is at its supported narrow width
      When I search for "Archive" and no project matches
      Then the full "Clear search" label is visible
      And the Clear search action is enabled
      When I activate Clear search
      Then the query clears and the search panel returns to its reset state
```
<!-- supplemental-cases-end -->

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
