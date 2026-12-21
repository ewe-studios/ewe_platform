# TitleBar

## Context

I use the component explorer to learn how TitleBar works.

## Product goals

- Move or close a desktop window with its title controls.
- Make this result observable. The window moves and its title stays visible.

## Owner's outcome

As an application user, I want to move or close a desktop window with its title controls.

<!-- story-kit-preview-start -->
[![title bar in the Kit gallery, 01-introduction with light theme](../../design/explorer-review/reference/light/01-introduction.jpg)](../../design/explorer-review/reference/light/01-introduction.jpg)

title bar in the Kit gallery, 01-introduction with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

The Kit gallery shell displays a draggable title bar.

## Behaviours

- The window receives one close request.
- The title content stays clear of the system buttons.

## Examples

### Narratives

1. The Kit gallery shell displays a draggable title bar.
2. Drag the empty title-bar space.
3. The window moves and its title stays visible.

### Activities

- Check the main interaction from the explorer.
- A drag that starts on a title-bar action does not move the window.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- TitleBar groups the state used in the example. A desktop window has one Close handler.

## End

The window moves and its title stays visible.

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
