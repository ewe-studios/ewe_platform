# Spinner — Recognize an ongoing task

## Context

I need to recognize ongoing work when the application cannot give a completion percentage.

## Product goals

Keep the loading state readable in Local and signed Server modes.

## Owner's outcome

I compare sizes, colors, shapes and motion without changing the task.

<!-- story-kit-preview-start -->
[![Light theme. Default, Color, Custom size, Icon, Easing](../../design/explorer-review/reference/light/70-spinner.jpg)](../../design/explorer-review/reference/light/70-spinner.jpg)

Light theme. Default, Color, Custom size, Icon, Easing. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The application owns the task. The gallery opens with ongoing motion and Medium size.

## Behaviours

- B1. The application announces a named task once when loading starts.
- B2. A new symbol or animation cycle keeps the same task and status.
- B3. Default uses Loader. Both Icon examples use LoaderCircle in different colors.
- B4. I change eight sizes together. Custom size stays at 64 pixels.

## Examples

### Positive example

#### Narratives

I compare Default with Icon to distinguish radial strokes from an open ring.

#### Activities

1. Open Spinner and compare all five sections.
2. Select Large and compare the eight adjustable symbols with the fixed Loader.

### Negative example

#### Narratives

Repeated motion must not announce another task or imply a completion value.

#### Activities

1. Observe a second cycle.
2. Check that the task name stays unchanged and no percentage appears.

## Entities and aggregates

The application owns the loading status. The gallery owns one size choice for eight examples.

## End

All nine symbols keep their shapes and colors after a size change.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#spinner)

Kit registers `SpinnerStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[103-icon](../103-icon/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
