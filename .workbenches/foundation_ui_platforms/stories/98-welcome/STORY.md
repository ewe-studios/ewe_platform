# Welcome — Read the introduction

## Context

Kit registers `WelcomeStory` for this panel.
The Welcome route opens Introduction directly. Kit renders its project README as selectable Markdown.

## Product goals

I can read the introduction in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can read the introduction. One introduction serves repeated requests.

<!-- story-kit-preview-start -->
[![Light theme. GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor](../../design/explorer-review/reference/light/01-introduction.jpg)](../../design/explorer-review/reference/light/01-introduction.jpg)

Light theme. GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The introduction is open.

## Behaviours

- B1. I open Introduction again. One introduction stays open.
- B2. I return to the same panel. No duplicate page appears.
- B3. I select a paragraph and scroll. The text remains selectable in the formatted document.
- B4. I open Introduction. The panel title reads Introduction.
- B5. I scroll down the introduction. I can select a new passage without opening another panel.

## Examples

### Example 1 — Read the introduction

#### Narratives

1. I open Introduction again.
2. I check that one introduction stays open.

#### Activities

- I open Introduction.
- I confirm that the panel title reads Introduction.

### Example 2 — I return to the same panel

One Introduction panel is already open.

#### Narratives

1. I return to the same panel.
2. I check that no duplicate page appears.

#### Activities

- I return to the same panel.
- Check that no duplicate page appears.

### Example 3 — Replace a selection after scrolling

#### Narratives

1. I select part of the opening paragraph.
2. I scroll to Development and select Desktop Gallery (Story).
3. I move that heading to the middle and copy it.

#### Activities

- Check that the clipboard contains only Desktop Gallery (Story).
- Check that the header stays fixed and the document stays open.

## Entities and aggregates

The Welcome example groups the introduction and selection. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

One introduction serves repeated requests. Welcome opens the Introduction document.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The gallery owns its examples. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
