# Accordion

## Context

I use the component explorer to learn how Accordion works.

## Product goals

- Inspect one answer at a time or keep several answers open.
- Make this result observable. Only the animation answer remains visible.

## Owner's outcome

As an application user, I want to inspect one answer at a time or keep several answers open.

## Start

The Default section is in single mode with “Is it accessible?” open with “Is it accessible?” open.

## Behaviours

- Only the second section is open.
- The border and icons distinguish the header from its answer.

## Examples

### Narratives

1. The Default section is in single mode with “Is it accessible?” open with “Is it accessible?” open.
2. Open “Is it animated?”.
3. Only the animation answer remains visible.

### Activities

- Check the main interaction from the explorer.
- Keep the disabled section closed when I activate it.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Accordion groups the state used in the example. One section is open and single mode is active.

## End

Only the animation answer remains visible.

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
