# Editor

## Context

I use Editor to revise a document and recover the previous text. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me revise a document and recover the previous text.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can revise a document and recover the previous text and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Code, Decorations, Completions and Options toolbar, Code example](../../design/explorer-review/reference/light/28-editor.jpg)](../../design/explorer-review/reference/light/28-editor.jpg)

Light theme. Code, Decorations, Completions and Options toolbar, Code example. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the Editor example or its shared host in the gallery.

## Behaviours

- Undo a text edit.
- Show resized editor text.
- Undo after a font change.
- Compare Code, Decorations and Completions with the [Kit Code view](../../design/explorer-review/reference/light/28-editor.jpg) and [story source](research/01-source.md).
- Keep each draft and selection separate. Apply Options across tabs.

## Examples

### Example Undo a text edit

I undo a completion and recover my original query.

#### Narratives

1. In Completions, I type fl and press Return to accept flag.
2. I undo the edit.
3. The line reads fl again.

#### Activities

- Undo a text edit.

### Example Show resized editor text

I select 16px in Options. The text grows and all 64 source lines retain their characters.

#### Narratives

1. Code shows the original ProjectOverview source at 13 pixels.
2. I select 16px in Options.
3. The text grows and all 64 source lines retain their characters.

#### Activities

- Show resized editor text.

### Example Undo after a font change

I undo the text edit. The original source returns and the editor can continue accepting input.

#### Narratives

1. The Editor example contains one text edit and uses a larger font.
2. I undo the text edit.
3. The original source returns and the editor can continue accepting input.

#### Activities

- Undo after a font change.

### Example Switch documents without losing work

1. I change 72 to 84 in Code.
2. I open Decorations and insert a blank line before Added.
3. The plus, minus and star move down one row.
4. I select Characters in Options and type fl in Completions.
5. I see flag, profile, file_loader and fallback in order.
6. I return to Code. Only 72 changed to 84.

## Entities and aggregates

Document, selection, and undo history. The gallery connects these entities in the example.

## End

I can check that the original source returns and the editor can continue accepting input.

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
