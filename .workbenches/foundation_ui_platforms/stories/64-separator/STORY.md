# Separator

## Context

I use the component explorer to learn how Separator works.

## Product goals

- See the boundary between adjacent regions.
- Make this result observable. Horizontal lines span across content and vertical lines divide adjacent items.

## Owner's outcome

As an application user, I want to see the boundary between adjacent regions.

<!-- story-kit-preview-start -->
[![Light theme. Horizontal, Vertical, In Context](../../design/explorer-review/reference/light/61-separator.jpg)](../../design/explorer-review/reference/light/61-separator.jpg)

Light theme. Horizontal, Vertical, In Context. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The Components search field contains “separator”. I see the Separator result before its detail opens.
I open this result in each delivery mode.

## Behaviours

I read the boundaries without activating a control. Each label hides the line behind it.
The separate base fixture checks focus between Before and After.

## Examples

### Narratives

I compare four horizontal rules, then four vertical rules. I read the same patterns in compact content.

### Activities

I compare solid and dashed lines with and without labels.
I read Hello GPUI Component above the rule and Docs, GitHub and Source below it.

## Entities and aggregates

Each rule has a direction, pattern and optional label. The page has no selection or reset state.

## End

I can distinguish all three groups without a line covering text.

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
