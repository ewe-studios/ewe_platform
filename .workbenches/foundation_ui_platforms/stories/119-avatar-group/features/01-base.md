# Feature: AvatarGroup — Base

## Context

This example tracks the ordered portraits and visible limit. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![avatar group in the Kit gallery, 06-avatar with light theme](../../../design/explorer-review/reference/light/06-avatar.jpg)](../../../design/explorer-review/reference/light/06-avatar.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Identify people in a limited group

  Rule: The visible members form the first part of the ordered group

    Scenario: B1 — I read the group
      Given six people share a group limited to three
      When I read the group
      Then the first three people appear in order

    Scenario: B2 — I disable the overflow symbol
      Given six people share three places with overflow enabled
      When I disable the overflow symbol
      Then no ellipsis appears and the limit stays three
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I read the group | the first three people appear in order |
| B2 | I disable the overflow symbol | no ellipsis appears and the limit stays three |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. The visible members form the first part of the ordered group.

## Invariants

I1. The visible members form the first part of the ordered group.
I2. Repeating an observation leaves the ordered portraits and visible limit unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
