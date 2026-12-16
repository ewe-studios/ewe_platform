# Collapsible

## Context

I use the component explorer to learn how Collapsible works.

## Product goals

- Reveal details without giving up the surrounding page.
- Make this result observable. Its options become visible below the trigger.

## Owner's outcome

As an application user, I want to reveal details without giving up the surrounding page.

## Start

The Settings example shows Notification settings.

## Behaviours

- The inner group remains closed.
- The detail appears under its trigger and the indicator changes direction.

## Examples

### Narratives

1. The Settings example shows Notification settings.
2. Expand Notification settings.
3. Its options become visible below the trigger.

### Activities

- Check the main interaction from the explorer.
- Closing the group hides its options and preserves their values.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Collapsible groups the state used in the example. An outer group contains a closed inner group.

## End

Its options become visible below the trigger.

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
