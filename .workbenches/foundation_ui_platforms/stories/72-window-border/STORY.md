# WindowBorder

## Context

I use the component explorer to learn how WindowBorder works.

## Product goals

- Resize a desktop window from a free edge or corner.
- Make this result observable. The tiled edge loses its outer inset.

## Owner's outcome

As an application user, I want to resize a desktop window from a free edge or corner.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

The desktop host uses a window border with an untiled left edge.

## Behaviours

- Both dimensions increase.
- The tiled left edge has no outer inset.

## Examples

### Narratives

1. The desktop host uses a window border with an untiled left edge.
2. Tile the left edge.
3. The tiled edge loses its outer inset.

### Activities

- Check the main interaction from the explorer.
- Check only the edges the platform exposes to the application.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- WindowBorder groups the state used in the example. A window has a free bottom-right corner.

## End

The tiled edge loses its outer inset.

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
