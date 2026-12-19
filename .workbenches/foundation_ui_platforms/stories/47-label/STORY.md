# Label

## Context

I use Label to find text in a label while protecting masked values. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me find text in a label while protecting masked values.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can find text in a label while protecting masked values and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Default, Highlighting, Layout, Masked](../../design/explorer-review/reference/light/39-label.jpg)](../../design/explorer-review/reference/light/39-label.jpg)

Light theme. Default, Highlighting, Layout, Masked. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the Label example or its shared host in the gallery.

## Behaviours

- Match a character range.
- Hide a masked value.
- Compare highlights with masking.

## Examples

### Example Match a character range

I search for 中文. The result spans exactly the two matching characters.

#### Narratives

1. The label contains AAA中文BB.
2. I search for 中文.
3. The result spans exactly the two matching characters.

#### Activities

- Match a character range.

### Example Hide a masked value

I inspect its display and accessibility name. Both omit the private characters.

#### Narratives

1. Masking is enabled for a private label.
2. I inspect its display and accessibility name.
3. Both omit the private characters.

#### Activities

- Hide a masked value.

### Example Compare highlights with masking

I activate Mask. The private characters are unavailable in the display and accessibility output.

#### Narratives

1. The Highlighting example highlights 中文 inside AAA中文BB.
2. I activate Mask.
3. The private characters are unavailable in the display and accessibility output.

#### Activities

- Compare highlights with masking.

## Entities and aggregates

Label text, match span, and mask. The gallery connects these entities in the example.

## End

I can check that the private characters are unavailable in the display and accessibility output.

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

## Gallery sequence

I read Default, Highlighting, Layout and Masked in order.
I enter 中文 or system. I select Prefix Match under Options to limit matches to the start.
I compare the three alignments and the wrapped label.
I use Mask or the balance eye to hide and restore both examples and the amount.
The [13 examples](features/03-story.md#scenarios) and [measured light reference](checks/04-acceptance/visuals.md) define the checks.
