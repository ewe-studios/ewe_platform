# Popup — Keep a popup in bounds

## Context

A leading corner anchors a popup near the window edge. I want to keep a popup in bounds.

## Product goals

- Keep a popup in bounds.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

The window has limited space on one side. I open the Boundary example beside the window edge. The panel adjusts its position and its commands remain reachable.

<!-- story-kit-preview-start -->
[![popup in the Kit gallery, 52-popover with light theme](../../design/explorer-review/reference/light/52-popover.jpg)](../../design/explorer-review/reference/light/52-popover.jpg)

popup in the Kit gallery, 52-popover with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

A leading corner anchors a popup near the window edge. For the gallery example, the window has limited space on one side.

## Behaviours

- B1. When I open the popup, its content fits within the available window.
- B2. I reverse the reading direction away from the boundary. The leading corner moves from left to right.
- B3. I open the Boundary example beside the window edge. The panel adjusts its position and its commands remain reachable.
- B4. When I request placement at the clipped corner, the adjusted panel keeps its commands inside the window.

## Examples

### Positive example

#### Narratives

The window has limited space on one side. I open the Boundary example beside the window edge. The panel adjusts its position and its commands remain reachable.

#### Activities

1. I open the Boundary example beside the window edge.
2. Check that the panel adjusts its position and its commands remain reachable.

### Negative example

#### Narratives

The anchor touches the right edge. When I request placement at the clipped corner, the adjusted panel keeps its commands inside the window.

#### Activities

1. Start with this condition. The anchor touches the right edge.
2. I request placement at the clipped corner.
3. Check that the adjusted panel keeps its commands inside the window.

## Entities and aggregates

The Popup example keeps the anchor and the available window area together. The application supplies the initial data.

## End

The panel adjusts its position and its commands remain reachable. For the negative example, the adjusted panel keeps its commands inside the window.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#popover)

This example shares `PopoverStory`. Kit has no dedicated `PopupStory` registration. The proposed plans need owner approval before implementation.

### Related children and dependencies

[58-layout-direction](../58-layout-direction/STORY.md)
