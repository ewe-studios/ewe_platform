# Feature: AvatarGroup — Styled component

## Context

This example tracks the ordered portraits and visible limit. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![avatar group in the Kit gallery, 06-avatar with light theme](../../../design/explorer-review/reference/light/06-avatar.jpg)](../../../design/explorer-review/reference/light/06-avatar.jpg)

avatar group in the Kit gallery, 06-avatar with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Identify people in a limited group

  Rule: The first member stays on the reading start edge

    Scenario: B3 — I reverse the reading direction
      Given the group has overlapping portraits
      When I reverse the reading direction
      Then the first portrait moves to the new start edge and overlaps the second
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I reverse the reading direction | the first portrait moves to the new start edge and overlaps the second |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The first member stays on the reading start edge.

## Invariants

I1. The visible members form the first part of the ordered group.
I2. Repeating an observation leaves the ordered portraits and visible limit unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
