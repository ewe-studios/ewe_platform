# DescriptionList

## Context

I use DescriptionList to read each label with its corresponding value after reflow. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me read each label with its corresponding value after reflow.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can read each label with its corresponding value after reflow and verify the result in the component gallery.

## Start

I open the DescriptionList example or its shared host in the gallery.

## Behaviours

- Keep label and value paired.
- Show a wide value in stacked layout.
- Compare layout options.

## Examples

### Example Keep label and value paired

I reorder the view from columns to stacked rows. Each term keeps its original value.

#### Narratives

1. Owner maps to Pat and Status maps to Active.
2. I reorder the view from columns to stacked rows.
3. Each term keeps its original value.

#### Activities

- Keep label and value paired.

### Example Show a wide value in stacked layout

I select stacked layout. The wide description spans its available row and its label stays visible.

#### Narratives

1. The list has three columns and one wide description.
2. I select stacked layout.
3. The wide description spans its available row and its label stays visible.

#### Activities

- Show a wide value in stacked layout.

### Example Compare layout options

I change the column layout. The value remains beside its label in reading order and the separator starts a new row.

#### Narratives

1. The description list shows a Markdown value and a separator.
2. I change the column layout.
3. The value remains beside its label in reading order and the separator starts a new row.

#### Activities

- Compare layout options.

## Entities and aggregates

Term, value, span, and separator. The gallery connects these entities in the example.

## End

I can check that the value remains beside its label in reading order and the separator starts a new row.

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
