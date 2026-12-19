# Icon — Identify a command by its symbol

## Context

Kit registers `IconStory` for this panel.
The example tracks the action name and glyph.

## Product goals

I can identify a command by its symbol in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can identify a command by its symbol. A symbol change preserves the command name.

<!-- story-kit-preview-start -->
[![Six Kit Icon sections](../../design/explorer-review/reference/light/34-icon.jpg)](../../design/explorer-review/reference/light/34-icon.jpg)

Six Kit Icon sections. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Search shows a magnifying glass. Searching shows a rotating open circle.
The base checks supply different symbols. The gallery has no control to replace a symbol.

## Behaviours

- B1. In the base example, I replace the symbol. The command retains its Search name.
- B2. I read the command without its symbol. The name still identifies Search.
- B3. I compare the search symbol with its colored copy. The same shape appears in two colors.
- B4. I inspect Search and Searching. Search shows a magnifying glass and Searching shows a rotating open circle.
- B5. I inspect Custom Size. I see 10 centered inside a small outlined square.

## Examples

### Example 1 — Identify a command by its symbol

#### Narratives

1. I choose Search in the first row.
2. I read “Search selected from the button.”

#### Activities

- I inspect Search and Searching. I press Searching and the message stays unchanged.
- I press Search. I open Actions and press Escape. The button report stays visible.
- I open Actions and choose Search.
- I read “Search selected from the menu.”

### Example 2 — I read the base command without its symbol

Search has a name and a symbol.

#### Narratives

1. I read the command without its symbol.
2. I check that the name still identifies Search.

#### Activities

- I read the command without its symbol.
- Check that the name still identifies Search.

### Example 3 — Compare all six sections

#### Narratives

1. I compare two lenses and the three controls in SVG bytes.
2. I compare the right arrows after Clone and Entity.
3. I read the seven symbols and compare the green and red corners.
4. I try the three heart buttons and the outlined 10. My previous report stays visible.

#### Activities

- I compare [each frame and its contents](checks/04-acceptance/visuals.md) with Kit.
- I use the pointer and keyboard to distinguish a menu selection from dismissal.

## Entities and aggregates

The Icon example groups the action name and glyph. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

A symbol change preserves the command name. The busy example remains distinct from the available command.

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

Check 04 runs after the gallery feature.
[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
