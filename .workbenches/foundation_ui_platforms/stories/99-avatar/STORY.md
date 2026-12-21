# Avatar — Recognize a person without a portrait

## Context

Kit registers `AvatarStory` for this panel.
The example tracks the portrait and fallback.

## Product goals

I can recognize a person without a portrait in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can recognize a person without a portrait. An available portrait takes priority over initials.

<!-- story-kit-preview-start -->
[![Light theme. Image, Fallback, Group, Custom shape, Custom style](../../design/explorer-review/reference/light/06-avatar.jpg)](../../design/explorer-review/reference/light/06-avatar.jpg)

Light theme. Image, Fallback, Group, Custom shape, Custom style. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Jason Lee has a portrait and initials.

## Behaviours

- B1. I request his identity. The portrait takes priority.
- B2. I remove his portrait. The initials JL replace the missing portrait.
- B3. I compare the custom shape and custom style. Both portraits measure 100 pixels and only the custom style has a three-pixel border.
- B4. I compare the three fallback examples. I see JL, a user symbol and a building symbol.
- B5. I compare Image with Fallback. Jason Lee has a portrait in Image and JL in Fallback.
- B6. I compare the two centered groups. The first shows three portraits. The second shows five and a separate ellipsis.

## Examples

### Example 1 — Recognize a person without a portrait

#### Narratives

1. I request his identity.
2. I check that the portrait takes priority.

#### Activities

- I compare the three fallback examples.
- I confirm that I see JL, a user symbol and a building symbol.

### Example 2 — I remove his portrait

The base example supplies a named portrait. The Kit gallery shows both states together.

#### Narratives

1. I remove his portrait.
2. I check that the initials JL replace the missing portrait.

#### Activities

- I remove his portrait.
- Check that the initials JL replace the missing portrait.

## Entities and aggregates

The Avatar example groups the portrait and fallback. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

An available portrait takes priority over initials. The fallback depends on the supplied identity.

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

[AvatarGroup](../119-avatar-group/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Compare the gallery

I open Avatar at Medium. I compare Image, Fallback, Group, Custom shape and Custom style in order.
I change Size. The first three sections change together. Both custom portraits stay 100 pixels across.
I use the [nine cases](features/03-story.md#scenarios) and [light reference measurements](checks/04-acceptance/visuals.md).
Only the separate Explorer preview offers image removal, failure and reset.
