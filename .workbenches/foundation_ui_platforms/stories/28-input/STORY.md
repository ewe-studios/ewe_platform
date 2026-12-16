# Input

## Context

I use Input to enter a phone number and check its underlying digits. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me enter a phone number and check its underlying digits.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can enter a phone number and check its underlying digits and verify the result in the component gallery.

## Start

I open the Input example or its shared host in the gallery.

## Behaviours

- Normalize phone entry.
- Show a formatted phone value.
- Compare raw and formatted text.

## Examples

### Example Normalize phone entry

I enter 4155550123. The raw value is 4155550123.

#### Narratives

1. The phone field is empty.
2. I enter 4155550123.
3. The raw value is 4155550123.

#### Activities

- Normalize phone entry.

### Example Show a formatted phone value

I view the field. The displayed value is (415)-555-0123.

#### Narratives

1. The phone mask is active and the raw value is 4155550123.
2. I view the field.
3. The displayed value is (415)-555-0123.

#### Activities

- Show a formatted phone value.

### Example Compare raw and formatted text

I type 4155550123. The two readouts distinguish the digits from the formatted value.

#### Narratives

1. The Phone mask example is open.
2. I type 4155550123.
3. The two readouts distinguish the digits from the formatted value.

#### Activities

- Compare raw and formatted text.

## Entities and aggregates

Phone value, raw digits, and mask. The gallery connects these entities in the example.

## End

I can check that the two readouts distinguish the digits from the formatted value.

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
