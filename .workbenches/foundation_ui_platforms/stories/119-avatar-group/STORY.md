# AvatarGroup — Identify people in a limited group

## Context

This example shares `AvatarStory`. Kit has no separate AvatarGroup registration. The Base showcase also uses initials and a count.
The example tracks the ordered portraits and visible limit.

## Product goals

I can identify people in a limited group in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can identify people in a limited group. The visible members form the first part of the ordered group.

<!-- story-kit-preview-start -->
[![avatar group in the Kit gallery, 06-avatar with light theme](../../design/explorer-review/reference/light/06-avatar.jpg)](../../design/explorer-review/reference/light/06-avatar.jpg)

avatar group in the Kit gallery, 06-avatar with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

Six people share a group limited to three.

## Behaviours

- B1. I read the group. The first three people appear in order.
- B2. I disable the overflow symbol. No ellipsis appears and the limit stays three.
- B3. I reverse the reading direction. The first portrait moves to the new start edge and overlaps the second.
- B4. I compare the six and eleven portrait groups. The first shows three portraits and the second shows five with an ellipsis.
- B5. I inspect a group exactly at its limit. No overflow symbol appears.

## Examples

### Example 1 — Identify people in a limited group

#### Narratives

1. I read the group.
2. I check that the first three people appear in order.

#### Activities

- I compare the six and eleven portrait groups.
- I confirm that the first shows three portraits and the second shows five with an ellipsis.

### Example 2 — I disable the overflow symbol

Six people share three places with overflow enabled.

#### Narratives

1. I disable the overflow symbol.
2. I check that no ellipsis appears and the limit stays three.

#### Activities

- I disable the overflow symbol.
- Check that no ellipsis appears and the limit stays three.

## Entities and aggregates

The AvatarGroup example groups the ordered portraits and visible limit. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

The visible members form the first part of the ordered group. An ellipsis requires both overflow and an enabled indicator.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The gallery owns its examples. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)

[Avatar](../99-avatar/STORY.md)
