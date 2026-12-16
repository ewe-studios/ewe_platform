# EditorDiff

## Context

I use EditorDiff to compare original and modified lines without losing alignment. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me compare original and modified lines without losing alignment.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can compare original and modified lines without losing alignment and verify the result in the component gallery.

## Start

I open the EditorDiff example or its shared host in the gallery.

## Behaviours

- Synchronize vertical scroll.
- Preserve source when changing gutters.
- Compare synchronized scrolling.

## Examples

### Example Synchronize vertical scroll

I set Original to a vertical offset of 200 pixels. Modified also has a vertical offset of 200 pixels.

#### Narratives

1. The original and modified editors have vertical offset zero.
2. I set Original to a vertical offset of 200 pixels.
3. Modified also has a vertical offset of 200 pixels.

#### Activities

- Synchronize vertical scroll.

### Example Preserve source when changing gutters

I change the gutter layout. The number columns move and the same source lines stay aligned.

#### Narratives

1. The original and modified panes display a change.
2. I change the gutter layout.
3. The number columns move and the same source lines stay aligned.

#### Activities

- Preserve source when changing gutters.

### Example Compare synchronized scrolling

I scroll Original. Modified follows and the original and modified contents are intact.

#### Narratives

1. The Editor Diff panes show the same start position with mirrored gutters.
2. I scroll Original.
3. Modified follows and the original and modified contents are intact.

#### Activities

- Compare synchronized scrolling.

## Entities and aggregates

Original editor, modified editor, vertical offset, and gutter. The gallery connects these entities in the example.

## End

I can check that Modified follows and the original and modified contents are intact.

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
