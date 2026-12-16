# Dock

## Context

I use the component explorer to learn how Dock works.

## Product goals

- Arrange workspace panels and restore a known layout.
- Make this result observable. Preview returns to its saved position.

## Owner's outcome

As an application user, I want to arrange workspace panels and restore a known layout.

## Start

The saved dock layout has Preview beside Editor and Preview has moved.

## Behaviours

- Preview returns beside Editor.
- The content retracts and the bottom tab strip stays available.

## Examples

### Narratives

1. The saved dock layout has Preview beside Editor and Preview has moved.
2. Choose Restore layout.
3. Preview returns to its saved position.

### Activities

- Check the main interaction from the explorer.
- Lock the layout before attempting to move a pane.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Dock groups the state used in the example. The saved layout has Preview beside Editor and the current layout has Preview elsewhere.

## End

Preview returns to its saved position.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The plans remain proposed.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
