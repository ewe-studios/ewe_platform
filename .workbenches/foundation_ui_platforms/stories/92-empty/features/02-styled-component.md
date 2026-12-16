# Empty — Styled component

## Context

The header groups media, title and description. Optional actions follow the header.

## Actions

Read the text below 还没有共享文件. Read Minimal.

## Scope

Use the [19 gallery cases](../checks/04-acceptance/gallery.feature) for exact text and actions.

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

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
