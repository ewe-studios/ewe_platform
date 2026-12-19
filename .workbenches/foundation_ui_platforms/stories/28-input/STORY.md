# Input

## Context

I compare editable, protected and formatted fields. I can choose a suggestion or keep my own text. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me enter a phone number and check its underlying digits.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I can verify what each field accepts, displays and preserves when I change focus or use a keyboard command.

<!-- story-kit-preview-start -->
[![Light theme. Default, States, Content type, Alignment heading and description](../../design/explorer-review/reference/light/36-input-visual-only.jpg)](../../design/explorer-review/reference/light/36-input-visual-only.jpg)

Light theme. Default, States, Content type, Alignment heading and description. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the Input example or its shared host in the gallery.

## Behaviours

- Normalize phone entry.
- Show a formatted phone value.
- Compare raw and formatted text.

## Examples

### Example Normalize phone entry

I enter 4155550198. The raw value is 4155550198.

#### Narratives

1. The phone field is empty.
2. I enter 4155550198.
3. The raw value is 4155550198.

#### Activities

- Normalize phone entry.

### Example Show a formatted phone value

I view the field. The displayed value is (415)-555-0198.

#### Narratives

1. The phone mask is active and the raw value is 4155550198.
2. I view the field.
3. The displayed value is (415)-555-0198.

#### Activities

- Show a formatted phone value.

### Example Compare raw and formatted text

I type 4155550198. The readouts show (415)-555-0198 and 4155550198.

#### Narratives

1. The Phone mask example is open.
2. I type 4155550198.
3. The readouts show (415)-555-0198 and 4155550198.

#### Activities

- Compare raw and formatted text.

### Example Choose a metric without losing the query

#### Narratives

1. I type `cpu` in List. I see `cpu.load`, `cpu.temperature` and `disk.cpu_wait`.
2. I press Down twice. The highlight moves to `cpu.temperature`. The query stays `cpu`.
3. I press Up and Enter. List shows `cpu.load` and closes the menu.

#### Activities

- Compare all [18 sections](checks/04-acceptance/visuals.md) and their labels.
- Check protected fields, masks, selection, token deletion and independent suggestions in [both modes](features/03-story.md#scenarios).

## Entities and aggregates

A mask adds separators to raw digits. A suggestion has a label and a selection state. A token keeps its identity during edits.

## End

I can compare both phone values, accept a metric and verify that unrelated fields retain their text.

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
