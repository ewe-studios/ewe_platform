# Empty — Styled component

## Context

The themed view presents the query and the matching projects. These scenarios describe proposed Foundation outcomes.

## Actions

The search returns no projects. I inspect the empty search in a narrow view. Check that No projects found and Clear search remain readable together.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I inspect the empty search in a narrow view. No projects found and Clear search remain readable together.
- L2. When I narrow the layout, the message does not cover Clear search.

## Invariants

- I1. An empty result cannot retain a selected project.

## Scenarios

```gherkin
Feature: Empty — Styled component
  Rule: An empty result cannot retain a selected project
    Scenario: Recover from an empty search
      Given the search returns no projects
      When I inspect the empty search in a narrow view
      Then No projects found and Clear search remain readable together

    Scenario: The empty view contains a long message
      Given the empty view contains a long message
      When I narrow the layout
      Then the message does not cover Clear search
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 29-empty](../../../design/explorer-review/reference/light/29-empty.jpg)
