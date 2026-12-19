# Empty — Base behavior

## Context

The page owns the filter. It compares lowercase names with the lowercase query.

<!-- story-kit-preview-start -->
[![Light theme. Default, Outline, Background, Avatar heading and description](../../../design/explorer-review/reference/light/29-empty.jpg)](../../../design/explorer-review/reference/light/29-empty.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

Start each example with an empty project field. Type Archive in one example. Type wEb in the other.

## Scope

Use the [19 gallery cases](03-story.md#scenarios) for exact text and actions.

## Laws

- L1. Archive removes every row and wEb matches only Website.

## Invariants

- I1. A search never changes the project in Default.

## Scenarios

```gherkin
Feature: Empty — Base behavior
  Rule: Each example keeps its own state
    Scenario: No project matches Archive
      Given the project field is empty
      And the results are Design system, Website and Mobile app
      When I type Archive
      Then No projects found replaces every row

    Scenario: Mixed case matches a substring
      Given the project field is empty
      And the results are Design system, Website and Mobile app
      When I type wEb
      Then only Website remains
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: An empty project result cannot retain a selected project

    Scenario: Block Next after the selected project disappears from search
      Given "Project Alpha" is selected and Next is available in the project chooser
      When I search for "zzz" and no project matches
      Then the project chooser has no selection
      And Next is disabled
      When I attempt to activate Next
      Then no project opens
```
<!-- supplemental-cases-end -->

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
