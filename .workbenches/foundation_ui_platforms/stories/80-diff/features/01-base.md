# Diff — Base behavior

## Context

The headless example tracks the file and its current changed range without a visual theme. These scenarios describe proposed Foundation outcomes.

## Actions

A file has two changed ranges and the first is current. I choose Next change. Check that the second range becomes current.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I choose Next change. The second range becomes current.
- L2. When I load an unchanged file, Previous change and Next change are both disabled.

## Invariants

- I1. The current range belongs to the displayed file.

## Scenarios

```gherkin
Feature: Diff — Base behavior
  Rule: The current range belongs to the displayed file
    Scenario: Find the next change
      Given a file has two changed ranges and the first is current
      When I choose Next change
      Then the second range becomes current

    Scenario: The first file has changes
      Given the first file has changes
      When I load an unchanged file
      Then Previous change and Next change are both disabled
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
