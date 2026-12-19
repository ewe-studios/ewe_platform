# Shell — Compare live and paused prices

## Context

Kit registers `ShellStory` for this panel. Use the desktop gallery only.
The example tracks the feed and board snapshots.

## Product goals

I can compare live and paused prices in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can compare live and paused prices. A feed choice replaces the previous choice.

<!-- story-kit-preview-start -->
[![Light theme. Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial)](../../design/explorer-review/reference/light/63-shell-visual-only.jpg)](../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Light theme. Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The desktop market board uses a live feed.

## Behaviours

- B1. I select the faster quote feed. One feed becomes active.
- B2. I select that feed again. The board count stays unchanged.
- B3. I compare the two boards. Both align prices under Last and changes under Change.
- B4. I pause one board while quotes change. Its prices stay fixed while the other board updates.
- B5. I resume the paused board. It shows current quotes again.

## Examples

### Example 1 — Compare live and paused prices

#### Narratives

1. I select the faster quote feed.
2. I check that one feed becomes active.

#### Activities

- I pause one board while quotes change.
- I confirm that its prices stay fixed while the other board updates.

### Example 2 — I select that feed again

The faster feed is active.

#### Narratives

1. I select that feed again.
2. I check that the board count stays unchanged.

#### Activities

- I select that feed again.
- Check that the board count stays unchanged.

## Entities and aggregates

The Shell example groups the feed and board snapshots. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

A feed choice replaces the previous choice. A pause only freezes the selected board.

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

## Desktop examples

I watch Apple from either board. Both boards mark one row. I can watch all ten or clear all marks.
I pause Rust at tick zero. At tick one JavaScript shows Apple at 214.46 while Rust still shows 214.29.
Resume restores the same tick on both sides. Repaint alone preserves prices while frames continue.
Changing motion policy leaves the card still. Run motion moves it independently of the feed.

[Compare each section](checks/04-acceptance/visuals.md) · [Run all 15 examples](features/03-story.md#scenarios)
