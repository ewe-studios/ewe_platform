# Scroll

## Context

I use the component explorer to learn how Scroll works.

## Product goals

- Read a region that extends in two directions.
- Make this result observable. The vertical position changes and the right edge stays visible.

## Owner's outcome

As an application user, I want to read a region that extends in two directions.

<!-- story-kit-preview-start -->
[![scroll in the Kit gallery, 59-scrollbar with light theme](../../design/explorer-review/reference/light/59-scrollbar.jpg)](../../design/explorer-review/reference/light/59-scrollbar.jpg)

scroll in the Kit gallery, 59-scrollbar with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

The shared Scrollbar example is at the bottom-right corner.

## Behaviours

- The horizontal offset changes and the vertical offset stays zero.
- The final content is visible and stays within the viewport bounds.

## Examples

### Narratives

1. The shared Scrollbar example is at the bottom-right corner.
2. Scroll upward.
3. The vertical position changes and the right edge stays visible.

### Activities

- Check the main interaction from the explorer.
- An axis stays at its initial offset when its content fits.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Scroll groups the state used in the example. Both axes overflow and both offsets are at zero.

## End

The vertical position changes and the right edge stays visible.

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
