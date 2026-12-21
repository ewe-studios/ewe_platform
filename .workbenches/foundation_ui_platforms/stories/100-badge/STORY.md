# Badge — Read the unread count

## Context

Kit registers `BadgeStory` for this panel.
The example tracks the unread count and display limit.

## Product goals

I can read the unread count in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can read the unread count. The display limit never changes the unread count.

<!-- story-kit-preview-start -->
[![Light theme. Icon, Count, Badge icon, Dot, Color, Nested](../../design/explorer-review/reference/light/07-badge.jpg)](../../design/explorer-review/reference/light/07-badge.jpg)

Light theme. Icon, Count, Badge icon, Dot, Color, Nested. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The gallery starts with Size set to Medium. The separate application example contains an inbox with 103 unread messages.

## Behaviours

- B1. I read the exact count. The count is 103.
- B2. I clear the unread messages. The numeric indicator disappears and the inbox remains available.
- B3. I compare a count of 3 with 103 under a limit of 99. I see 3 and 99+ on the respective badges.
- B4. I open the Dot example. The dot contains no number.
- B5. I compare the Color examples. I see a blue count of 3 and a green dot.

The [gallery comparison](checks/04-acceptance/visuals.md) defines the six groups, picture identities, size changes and corners.
The Inbox, Clear, Reset and Document pin checks belong to the separate application preview.

## Examples

### Example 1 — Read the unread count

#### Narratives

1. I read the exact count.
2. I check that the count is 103.

#### Activities

- I open the Dot example.
- I confirm that the dot contains no number.

### Example 2 — I clear the unread messages

The inbox has unread messages.

#### Narratives

1. I clear the unread messages.
2. I check that the numeric indicator disappears and the inbox remains available.

#### Activities

- I clear the unread messages.
- Check that the numeric indicator disappears and the inbox remains available.

## Entities and aggregates

The Badge example groups the unread count and display limit. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

The display limit never changes the unread count. A dot carries no numeric label.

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

[Avatar](../99-avatar/STORY.md) · [Icon](../103-icon/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
