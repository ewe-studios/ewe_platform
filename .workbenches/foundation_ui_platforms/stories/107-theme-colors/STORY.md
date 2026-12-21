# ThemeColors — Preview colors before applying a theme

## Context

Kit registers `ThemeColorsStory` for this panel.
The example tracks the preview and active theme.

## Product goals

I can preview colors before applying a theme in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can preview colors before applying a theme. Only an explicit application changes the active theme.

<!-- story-kit-preview-start -->
[![Light theme. Theme selector, Set Theme, Options, category search, Global, Primary, Secondary, Accent, Base (partial)](../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)](../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)

Light theme. Theme selector, Set Theme, Options, category search, Global, Primary, Secondary, Accent, Base (partial). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The window uses a light theme.

## Behaviours

- B1. I select a different dark theme for preview. The preview names the dark theme.
- B2. I leave the preview unapplied. The active theme remains light.
- B3. I compare the dark preview with the window. The samples use dark colors while the surrounding window stays light.
- B4. I choose Set Theme for the preview. The surrounding window adopts the selected colors.
- B5. I reopen the theme list. The selected theme carries the active mark.

## Examples

### Example 1 — Preview colors before applying a theme

#### Narratives

1. I select a different dark theme for preview.
2. I check that the preview names the dark theme.

#### Activities

- I choose Set Theme for the preview.
- I confirm that the surrounding window adopts the selected colors.

### Example 2 — I leave the preview unapplied

A dark preview is open in a light window.

#### Narratives

1. I leave the preview unapplied.
2. I check that the active theme remains light.

#### Activities

- I leave the preview unapplied.
- Check that the active theme remains light.

### Example 3 — Find and copy a color

#### Narratives

1. I search for Primary. I see all four Primary colors and both matching Sidebar names.
2. I clear Search and compare Global Overlay with transparent Tab Background.

#### Activities

- I filter Global Overlay by value. Only Overlay remains.
- I copy `#0000000d`. The clipboard and notification include the alpha digits.

[Gallery actions](features/03-story.md#scenarios) · [Measured Kit views](checks/04-acceptance/visuals.md)

## Entities and aggregates

The ThemeColors example groups the preview and active theme. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Only an explicit application changes the active theme. The active mark follows the applied theme.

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
