# Textarea

## Context

I use Textarea to write multiple lines or send a chat draft. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me write multiple lines or send a chat draft.
- Keep the same outcome in Local and in-process Server modes where the gallery supports them.

## Owner's outcome

I can write multiple lines or send a chat draft and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Textarea, No Wrap, Auto Grow, Spell Check, Auto Grow with No Wrap (heading)](../../design/explorer-review/reference/light/77-textarea.jpg)](../../design/explorer-review/reference/light/77-textarea.jpg)

Light theme. Textarea, No Wrap, Auto Grow, Spell Check, Auto Grow with No Wrap (heading). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the Textarea example in the gallery.

## Behaviours

- Insert a line break.
- Keep wrapped text readable.
- Compare editing and submission.

## Examples

### Example Insert a line break

I press Enter. First and Second appear on separate lines.

#### Narratives

1. The draft contains First Second and I select the space.
2. I press Enter.
3. First and Second appear on separate lines.

#### Activities

- Insert a line break.

### Example Keep wrapped text readable

I open the field with wrapping enabled. The sentence continues on the next display line and its value stays intact.

#### Narratives

1. A narrow textarea holds a long sentence.
2. I open the field with wrapping enabled.
3. The sentence continues on the next display line and its value stays intact.

#### Activities

- Keep wrapped text readable.

### Example Compare editing and submission

I press Enter in each example. Ordinary editing inserts a newline and the chat emits one submission.

#### Narratives

1. The Textarea and Submit on Enter examples hold separate drafts.
2. I press Enter in each example.
3. Ordinary editing inserts a newline and the chat emits one submission.

#### Activities

- Compare editing and submission.

## Gallery activities

I compare the eight [Kit sections](checks/04-acceptance/visuals.md) in order.
I insert text at the caret or replace a selection. I compare horizontal scrolling, growth and spelling suggestions.
I use Shift+Enter for another chat line. Enter sends one trimmed message and leaves the ordinary draft intact.
I paste images above a draft and remove one attachment. I save, edit, restore and send references with their identities intact.

## Entities and aggregates

Draft, caret, and line break. The gallery connects these entities in the example.

## End

I can check that ordinary editing inserts a newline and the chat emits one submission.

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
