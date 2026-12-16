# Resizable

## Context

I use the component explorer to learn how Resizable works.

## Product goals

- Resize adjacent areas while keeping both usable.
- Make this result observable. The left pane returns to 200 pixels.

## Owner's outcome

As an application user, I want to resize adjacent areas while keeping both usable.

## Start

The Programmatic Resize example has a 100 pixel left pane.

## Behaviours

- The first pane stops at 100 pixels.
- The left pane grows and the right pane shrinks.

## Examples

### Narratives

1. The Programmatic Resize example has a 100 pixel left pane.
2. Choose “Reset left → 200”.
3. The left pane returns to 200 pixels.

### Activities

- Check the main interaction from the explorer.
- Check that resizing the left pane preserves both pane names.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Resizable groups the state used in the example. Two panes start at 200 pixels and the first has a 100 pixel minimum.

## End

The left pane returns to 200 pixels.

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
