# DescriptionList

## Context

I use DescriptionList to read each label with its corresponding value after reflow. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me read each label with its corresponding value after reflow.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can read each label with its corresponding value after reflow and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Name, Description, Version, License, Author, Repository, Category, Platform](../../design/explorer-review/reference/light/22-descriptionlist.jpg)](../../design/explorer-review/reference/light/22-descriptionlist.jpg)

Light theme. Name, Description, Version, License, Author, Repository, Category, Platform. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the DescriptionList example or its shared host in the gallery.

## Behaviours

- Keep label and value paired.
- Show a wide value in stacked layout.
- Compare layout options.

## Examples

### Example Keep label and value paired

I enable Vertical. Each term keeps its original value.

#### Narratives

1. Version maps to 0.1.0 and Author maps to Longbridge.
2. I enable Vertical.
3. Each term keeps its original value.

#### Activities

- Keep label and value paired.

### Example Show a wide value in stacked layout

I enable Vertical. The wide description spans its available row and its label stays visible.

#### Narratives

1. The list has three columns and one wide description.
2. I enable Vertical.
3. The wide description spans its available row and its label stays visible.

#### Activities

- Show a wide value in stacked layout.

### Example Compare layout options

I enable Vertical and clear Bordered. Each label sits above its value and the blank separator follows Author.

#### Narratives

1. The description list shows a Markdown value and a separator.
2. I enable Vertical and clear Bordered.
3. Each label sits above its value and the blank separator follows Author.

#### Activities

- Compare layout options.

## Entities and aggregates

Term, value, span, and separator. The gallery connects these entities in the example.

## End

I can check that each label sits above its value and the blank separator follows Author.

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

[Measured Kit sections](checks/04-acceptance/visuals.md) show all eight pairs and the blank separator.
