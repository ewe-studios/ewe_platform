# Tabs

## Context

I use the component explorer to learn how Tabs works.

## Product goals

- Switch between views and keep unavailable views inactive.
- Make this result observable. The selected indicator moves to Documents.

## Owner's outcome

As an application user, I want to switch between views and keep unavailable views inactive.

## Start

Account is selected in the Tabs example.

## Behaviours

- Account stays selected.
- The underline moves to Documents.

## Examples

### Narratives

1. Account is selected in the Tabs example.
2. Activate Documents.
3. The selected indicator moves to Documents.

### Activities

- Check the main interaction from the explorer.
- Add a tab in Dynamic Tabs and confirm existing tabs keep their order.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Tabs groups the state used in the example. Account is selected and Profile is disabled.

## End

The selected indicator moves to Documents.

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
