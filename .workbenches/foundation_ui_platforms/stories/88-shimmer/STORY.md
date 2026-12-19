# Shimmer — Replay a single sweep

## Context

A label has completed its single sweep. I want to replay a single sweep.

## Product goals

- Replay a single sweep.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

The first sweep has stopped. I choose Replay in Play once. The highlight crosses the same label exactly once.

<!-- story-kit-preview-start -->
[![Light theme. Default, Color, Duration, Spread, Direction, Play once](../../design/explorer-review/reference/light/65-shimmer.jpg)](../../design/explorer-review/reference/light/65-shimmer.jpg)

Light theme. Default, Color, Duration, Spread, Direction, Play once. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A label has completed its single sweep. For the gallery example, the first sweep has stopped.

## Behaviours

- B1. When I request one replay, one new sweep starts and then stops.
- B2. I enable reduced motion on a wrapping label. The highlight stops and the text keeps its line breaks.
- B3. I choose Replay in Play once. The highlight crosses the same label exactly once.
- B4. When I request replay with reduced motion enabled, the label stays visible without movement.

- B5. I compare color, duration, spread and direction without changing the text.
- B6. I narrow the page. The long message wraps. Marker and the processing title keep the shared style.

## Examples

### Positive example

#### Narratives

The first sweep has stopped. I choose Replay in Play once. The highlight crosses the same label exactly once.

#### Activities

1. I choose Replay in Play once.
2. Check that the highlight crosses the same label exactly once.

### Negative example

#### Narratives

The reader requests reduced motion. When I request replay with reduced motion enabled, the label stays visible without movement.

#### Activities

1. Start with this condition. The reader requests reduced motion.
2. I request replay with reduced motion enabled.
3. Check that the label stays visible without movement.

## Entities and aggregates

The Shimmer example keeps the label and its replay count together. The application supplies the initial data.

## End

The highlight crosses the same label exactly once. For the negative example, the label stays visible without movement.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#shimmer)

Kit registers `ShimmerStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[Text](../48-text/STORY.md) · [Button](../02-button/STORY.md) · [Marker](../105-marker/STORY.md) · [Attachment](../77-attachment/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
