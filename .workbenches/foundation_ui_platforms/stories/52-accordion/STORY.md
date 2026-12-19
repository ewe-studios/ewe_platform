# Accordion

## Context

I use the component explorer to learn how Accordion works.

## Product goals

- Inspect one answer at a time or keep several answers open.
- Make this result observable. Only the animation answer remains visible in Default. Account Settings stays open.

## Owner's outcome

As an application user, I want to inspect one answer at a time or keep several answers open.

<!-- story-kit-preview-start -->
[![Default and Custom style in Kit](../../design/explorer-review/reference/light/02-accordion.jpg)](../../design/explorer-review/reference/light/02-accordion.jpg)

Default and Custom style in Kit. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The Default section is in single mode with “Is it accessible?” open.

## Behaviours

- Opening an enabled header replaces the previous answer in that group. Multiple lets both answers stay open.
- The border and icons distinguish the header from its answer.

## Examples

### Narratives

1. The Default section is in single mode with “Is it accessible?” open.
2. Open “Is it animated?”.
3. Only the animation answer remains visible in Default. Account Settings stays open.

### Activities

- Enable Multiple and open Privacy & Security. Keep Account Settings open.
- Change Size, Icons or Bordered in Default. Keep Custom style unchanged.
- Keep the disabled section closed when I activate it.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Accordion groups the state used in the example. Each group starts with its first answer open. Both use single mode.

## End

Only the animation answer remains visible in Default. Account Settings stays open.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The revised plans await review. Product work stays paused.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
