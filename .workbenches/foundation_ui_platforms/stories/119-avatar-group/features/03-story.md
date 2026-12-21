# Feature: AvatarGroup — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

In Group, show three overlapping portraits above five portraits and a separate ellipsis. The upper limit hides three supplied portraits.

[Related Kit page](../../99-avatar/features/03-story.md) · [Page measurements](../../99-avatar/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![avatar group in the Kit gallery, 06-avatar with light theme](../../../design/explorer-review/reference/light/06-avatar.jpg)

### Both rows in the Avatar example

Use the [account order and exact group widths](../../99-avatar/features/03-story.md#portrait-order-and-fallback-details).
Keep the two rows on the same center line. The upper row hides three accounts without a marker.
The lower row hides six accounts behind one separate ellipsis.

[See the scenarios for The overflow marker follows the visible portraits](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

This example tracks the ordered portraits and visible limit. This example shares `AvatarStory`. Kit has no separate AvatarGroup registration. The Base showcase also uses initials and a count. Compare the default limit of three with five of eleven. Distinguish the initials example with +3 from the portrait ellipsis.

## Scenarios

```gherkin
Feature: Identify people in a limited group

  Rule: An ellipsis requires both overflow and an enabled indicator

    Scenario: B4 — I compare the six and eleven portrait groups
      Given the Avatar panel shows two groups
      When I compare the six and eleven portrait groups
      Then the first shows three portraits and the second shows five with an ellipsis

    Scenario: B5 — I inspect a group exactly at its limit
      Given the indicator is enabled and the group is full
      When I inspect a group exactly at its limit
      Then no overflow symbol appears
```

<a id="scenario-reference-1"></a>

### Kit reference – The overflow marker follows the visible portraits

```gherkin
Rule: The overflow marker follows the visible portraits
Scenario: Keep the fifth portrait before the marker
  Given both groups use Medium
  When I choose Small
  Then the upper group spans approximately 58 pixels
  And the lower group spans approximately 119 pixels
  And account 150917089 remains the fifth visible portrait
  And four pixels separate its edge from the ellipsis
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I compare the six and eleven portrait groups | the first shows three portraits and the second shows five with an ellipsis |
| B5 | I inspect a group exactly at its limit | no overflow symbol appears |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. An ellipsis requires both overflow and an enabled indicator.

## Invariants

I1. The visible members form the first part of the ordered group.
I2. Repeating an observation leaves the ordered portraits and visible limit unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Use the Group and Limited group rows in the [Avatar acceptance checks](../../99-avatar/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
