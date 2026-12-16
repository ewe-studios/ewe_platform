# OtpInput

## Context

I use OtpInput to enter a one-time password across grouped cells. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me enter a one-time password across grouped cells.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can enter a one-time password across grouped cells and verify the result in the component gallery.

## Start

I open the OtpInput example or its shared host in the gallery.

## Behaviours

- Enter across a group boundary.
- Track the active cell.
- Compare editable and disabled codes.

## Examples

### Example Enter across a group boundary

I type 1234. The code contains 1234 in that order.

#### Narratives

1. A six-cell code has two groups of three cells.
2. I type 1234.
3. The code contains 1234 in that order.

#### Activities

- Enter across a group boundary.

### Example Track the active cell

I enter one more digit. The first cell after the gap fills and focus advances to the next cell.

#### Narratives

1. The first three cells of a grouped code are full.
2. I enter one more digit.
3. The first cell after the gap fills and focus advances to the next cell.

#### Activities

- Track the active cell.

### Example Compare editable and disabled codes

I type one digit into the grouped code. The next group gains the digit and the disabled value stays fixed.

#### Narratives

1. the cursor is at the first group boundary and the disabled code holds a value.
2. I type one digit into the grouped code.
3. The next group gains the digit and the disabled value stays fixed.

#### Activities

- Compare editable and disabled codes.

## Entities and aggregates

Code buffer, ordered cells, and group gaps. The gallery connects these entities in the example.

## End

I can check that the next group gains the digit and the disabled value stays fixed.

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
