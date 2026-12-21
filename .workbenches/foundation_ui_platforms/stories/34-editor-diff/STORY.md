# EditorDiff

## Context

I use EditorDiff to compare original and modified lines without losing alignment. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me compare original and modified lines without losing alignment.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can compare original and modified lines without losing alignment and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Options, Original and Modified editor_preview.rs with center-facing gutters](../../design/explorer-review/reference/light/27-editor-diff.jpg)](../../design/explorer-review/reference/light/27-editor-diff.jpg)

Light theme. Options, Original and Modified editor_preview.rs with center-facing gutters. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Editor Diff in the gallery. A gutter holds the line numbers, change signs and fold controls beside the code.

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

I choose Both on left. Original moves its gutter to the left and its vertical scrollbar to the right.

#### Narratives

1. Both panes show line 10 with Facing center active, all folds open and Find closed.
2. I choose Both on left in Options.
3. Original moves its numbers, minus signs and fold controls to the left.
4. Its vertical scrollbar moves to the right.
5. Modified keeps its gutter on the left and its vertical scrollbar on the right.
6. Line 10 stays level. Original still shows 72 and Modified still shows 84.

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

### Example Check the two read-only revisions

#### Narratives

1. I open Editor Diff. Options sits above Original and Modified.
2. I compare all 64 lines. Only lines 10, 38, 44 and 51 differ.
3. I copy “progress: 72.” from Original and “progress: 84.” from Modified.
4. I try to replace either number. Both documents keep their text and marks.

#### Activities

- Compare the [complete revisions](features/03-story.md#scenarios) in Local and signed Server modes.
- Choose Both on left and Facing center. Toggle Icons before line numbers in each layout.
- Follow the [visual checks](checks/04-acceptance/visuals.md) for the order of the symbols in each pane.
- Scroll Modified back to the top. Drag either scroll thumb. Check alignment before release.
- Read the long replacement on line 38 without moving Original horizontally.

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
