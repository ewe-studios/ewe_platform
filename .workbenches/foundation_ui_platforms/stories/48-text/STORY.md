# Text

## Context

I use Text to read and copy rich text without changing characters. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me read and copy rich text without changing characters.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can read and copy rich text without changing characters and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![text in the Kit gallery, 22-descriptionlist with light theme](../../design/explorer-review/reference/light/22-descriptionlist.jpg)](../../design/explorer-review/reference/light/22-descriptionlist.jpg)

text in the Kit gallery, 22-descriptionlist with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the Text example or its shared host in the gallery.

## Behaviours

- Preserve document text and link target.
- Apply the code style of the selected theme.
- Read a rich description value.

## Examples

### Example Preserve document text and link target

I read its parsed content. The label contains the braces and the destination stays /files/notes.

#### Narratives

1. A Markdown document links notes{1}.txt to /files/notes.
2. I read its parsed content.
3. The label contains the braces and the destination stays /files/notes.

#### Activities

- Preserve document text and link target.

### Example Apply the code style of the selected theme

I switch to dark theme. The code colors follow the dark theme and the selectable text is unchanged.

#### Narratives

1. A formatted text block contains inline code.
2. I switch to dark theme.
3. The code colors follow the dark theme and the selectable text is unchanged.

#### Activities

- Apply the code style of the selected theme.

### Example Read a rich description value

I render the shared example in both themes. The value remains readable and uses the same text in both themes.

#### Narratives

1. A Description List row contains a formatted value.
2. I render the shared example in both themes.
3. The value remains readable and uses the same text in both themes.

#### Activities

- Read a rich description value.

## Entities and aggregates

Document, range, text style, and link target. The gallery connects these entities in the example.

## End

I can check that the value remains readable and uses the same text in both themes.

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
