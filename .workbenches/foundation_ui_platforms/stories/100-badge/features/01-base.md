# Feature: Badge — Base

## Context

This example tracks the unread count and display limit. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Icon, Count, Badge icon, Dot, Color, Nested](../../../design/explorer-review/reference/light/07-badge.jpg)](../../../design/explorer-review/reference/light/07-badge.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read the unread count

  Rule: The display limit never changes the unread count

    Scenario: B1 — I read the exact count
      Given the inbox contains 103 unread messages
      When I read the exact count
      Then the count is 103

    Scenario: B2 — I clear the unread messages
      Given the inbox has unread messages
      When I clear the unread messages
      Then the numeric indicator disappears and the inbox remains available
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I read the exact count | the count is 103 |
| B2 | I clear the unread messages | the numeric indicator disappears and the inbox remains available |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. The display limit never changes the unread count.

## Invariants

I1. The display limit never changes the unread count.
I2. Repeating an observation leaves the unread count and display limit unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
