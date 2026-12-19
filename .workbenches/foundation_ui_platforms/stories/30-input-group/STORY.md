# InputGroup

## Context

I use InputGroup to edit a field and use its adjacent actions. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me edit a field and use its adjacent actions.
- Keep the same outcome in Local and signed Server modes for all gallery cases.

## Owner's outcome

I can edit a field and use its adjacent actions and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Default, Alignment, Icons, Text](../../design/explorer-review/reference/light/37-input-group.jpg)](../../design/explorer-review/reference/light/37-input-group.jpg)

Light theme. Default, Alignment, Icons, Text. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the InputGroup example under Components in the gallery.

## Behaviours

- Select the address.
- Keep actions distinct.
- Compare enabled and disabled actions.

- Compare all 20 sections in [Kit order](checks/04-acceptance/visuals.md).
- Use menus, edit drafts, submit the form and check validation in [both modes](features/03-story.md#scenarios).

## Examples

### Example Select the address

I invoke Select all. The selection covers https://gpui-kit.com.

#### Narratives

1. The address field contains https://gpui-kit.com.
2. I invoke Select all.
3. The selection covers https://gpui-kit.com.

#### Activities

- Select the address.

### Example Keep actions distinct

I move focus from the field to the button. Only the button shows action focus.

#### Narratives

1. The read-only address, Copy URL and Select all button share one frame.
2. I move focus from the field to the button.
3. Only the button shows action focus.

#### Activities

- Keep actions distinct.

### Example Compare enabled and disabled actions

I click disabled Search. Search produces zero actions and the field value stays the same.

#### Narratives

1. The Validation and disabled section shows disabled Search.
2. I click disabled Search.
3. Search produces zero actions and the field value stays the same.

#### Activities

- Compare enabled and disabled actions.

## Entities and aggregates

Address field, text selection, and adjacent button. The gallery connects these entities in the example.

## End

I can check that Search produces zero actions and the field value stays the same.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check that the numbered story has all required records. |

- [Base behavior](features/01-base.md) and its [proposed plan](plans/01-base.md).
- [Themed component](features/02-styled-component.md) and its [proposed plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and its [proposed plan](plans/03-story.md).
- [Source evidence and reference images](research/01-source.md).

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The base feature owns observed state and effects. The themed feature owns presentation. The gallery feature owns the example and its acceptance check.

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
