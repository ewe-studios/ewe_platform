# Diff — Base behavior

## Context

Track supplied lines separately from omitted lines. Expand all preserves the context setting. Collapse all restores it.

## Actions

I choose Next change twice. I choose Source file.

## Scope

[Story and examples](../STORY.md) · [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) · [Detailed cases](../checks/04-acceptance/gallery.feature)

## Laws

- L1. Navigation follows the top visible row across files.
- L2. Both change commands are disabled when I choose Source file.

## Invariants

- I1. Display options never edit the supplied text.

## Scenarios

```gherkin
Feature: Diff — Base behavior
  Rule: Navigation follows the top visible row across files.
    Scenario: Navigate from the opening position
      Given the first retry heading is at the top
      When I choose Next change twice
      Then the targets in order are lines 12 and 21 of the first file

    Scenario: Disable navigation
      Given the pull request has changes
      When I choose Source file
      Then both change commands are disabled
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
