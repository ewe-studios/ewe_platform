# Clipboard

## Context

I use Clipboard to copy the current field value. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me copy the current field value.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can copy the current field value and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Default, With Input](../../design/explorer-review/reference/light/15-clipboard.jpg)](../../design/explorer-review/reference/light/15-clipboard.jpg)

Light theme. Default, With Input. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the Clipboard example or its shared host in the gallery.

## Behaviours

- Copy the latest draft.
- Show copy feedback.
- Compare fixed and field-derived copies.

## Examples

### Example Copy the latest draft

I activate copy. The clipboard receives second once.

#### Narratives

1. The current field value changes from first to second.
2. I activate copy.
3. The clipboard receives second once.

#### Activities

- Copy the latest draft.

### Example Show copy feedback

I activate its copy action. The feedback confirms second and the input still displays second.

#### Narratives

1. The field contains second.
2. I activate its copy action.
3. The feedback confirms second and the input still displays second.

#### Activities

- Show copy feedback.

### Example Compare fixed and field-derived copies

I click the field copy action. The clipboard gets the new field value and the confirmation names that value.

#### Narratives

1. With Input is visible and its value has changed.
2. I click the field copy action.
3. The clipboard gets the new field value and the confirmation names that value.

#### Activities

- Compare fixed and field-derived copies.

## Entities and aggregates

Value provider, clipboard writer, and copied feedback. The gallery connects these entities in the example.

## End

I can check that the clipboard gets the new field value and the confirmation names that value.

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

## Gallery contract

I open [Clipboard](../../design/explorer-review/reference/light/15-clipboard.jpg) in Local and signed Server modes.
Default copies `masked :false`. With Input starts at `https://github.com`.
I replace the address with `Résumé 42`. Copy sends that exact text and shows `Copied value: Résumé 42`.
Each action ignores repeat activation during its own two-second check. The other action stays available.
I can also copy empty text and preserve spaces at both ends.
See the [eleven examples](features/03-story.md#scenarios) and [measured layout](checks/04-acceptance/visuals.md).
