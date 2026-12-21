# Feature: Badge — Styled component

## Context

This example tracks the unread count and display limit. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Light theme. Icon, Count, Badge icon, Dot, Color, Nested](../../../design/explorer-review/reference/light/07-badge.jpg)](../../../design/explorer-review/reference/light/07-badge.jpg)

Light theme. Icon, Count, Badge icon, Dot, Color, Nested. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read the unread count

  Rule: Only the displayed number uses the cap

    Scenario: B3 — I compare a count of 3 with 103 under a limit of 99
      Given the count limit is 99
      When I compare a count of 3 with 103 under a limit of 99
      Then I see 3 and 99+ on the respective badges
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare a count of 3 with 103 under a limit of 99 | I see 3 and 99+ on the respective badges |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Only the displayed number uses the cap.

## Invariants

I1. The display limit never changes the unread count.
I2. Repeating an observation leaves the unread count and display limit unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
