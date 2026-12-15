# Diff — Styled component

## Context

The themed view presents the file and its current changed range. These scenarios describe proposed Foundation outcomes.

## Actions

The second change is current in Unified. I switch from Unified to Split. Check that the marked lines still identify the second change in the same file.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I switch from Unified to Split. The marked lines still identify the second change in the same file.
- L2. When I switch from Split to Unified, no change marker appears in the gutter.

## Invariants

- I1. The current range belongs to the displayed file.

## Scenarios

```gherkin
Feature: Diff — Styled component
  Rule: The current range belongs to the displayed file
    Scenario: Find the next change
      Given the second change is current in Unified
      When I switch from Unified to Split
      Then the marked lines still identify the second change in the same file

    Scenario: The file contains no changes
      Given the file contains no changes
      When I switch from Split to Unified
      Then no change marker appears in the gutter
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 24-diff](../../../design/explorer-review/reference/light/24-diff.jpg)
