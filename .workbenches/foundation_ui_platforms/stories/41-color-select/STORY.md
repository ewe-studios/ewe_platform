# ColorSelect

## Context

I use ColorSelect to select a color through a framed form field. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me select a color through a framed form field.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can select a color through a framed form field and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![color select in the Kit gallery, 17-colorpicker with light theme](../../design/explorer-review/reference/light/17-colorpicker.jpg)](../../design/explorer-review/reference/light/17-colorpicker.jpg)

color select in the Kit gallery, 17-colorpicker with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the ColorSelect example or its shared host in the gallery.

## Behaviours

- Set an empty color value.
- Replace the placeholder with a value.
- Open the picker from the frame.

## Examples

### Example Set an empty color value

I select blue from its picker. The field reports blue as its committed value.

#### Narratives

1. The field has no committed color.
2. I select blue from its picker.
3. The field reports blue as its committed value.

#### Activities

- Set an empty color value.

### Example Replace the placeholder with a value

I choose blue. The field shows the blue swatch and the placeholder is absent.

#### Narratives

1. The empty field says Pick a color.
2. I choose blue.
3. The field shows the blue swatch and the placeholder is absent.

#### Activities

- Replace the placeholder with a value.

### Example Open the picker from the frame

I choose a swatch. Only the empty field gains the chosen color.

#### Narratives

1. The empty field's picker is open from a click on the field label.
2. I choose a swatch.
3. Only the empty field gains the chosen color.

#### Activities

- Open the picker from the frame.

## Entities and aggregates

Optional color value, framed opener, and placeholder. The gallery connects these entities in the example.

## End

I can check that only the empty field gains the chosen color.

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
