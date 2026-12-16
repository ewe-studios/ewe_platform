# GroupBox

## Context

I use the component explorer to learn how GroupBox works.

## Product goals

- Read related choices as a single group.
- Make this result observable. Product updates changes and its neighbor choices stay as they are.

## Owner's outcome

As an application user, I want to read related choices as a single group.

## Start

The Default example shows Email notifications.

## Behaviours

- The other two choices keep their values.
- Only the outlined fixture has a visible outline and both keep their headings.

## Examples

### Narratives

1. The Default example shows Email notifications.
2. Toggle Product updates.
3. Product updates changes and its neighbor choices stay as they are.

### Activities

- Check the main interaction from the explorer.
- The Without Title example keeps its content and omits title space.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- GroupBox groups the state used in the example. A group contains three notification choices.

## End

Product updates changes and its neighbor choices stay as they are.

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
