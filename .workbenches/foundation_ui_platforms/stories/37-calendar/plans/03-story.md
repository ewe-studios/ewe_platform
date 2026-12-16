# Plan for Calendar · Gallery story

Proposed revision. Product implementation remains paused. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Multiple months example starts at December 2026 and clips February 2027.
2. I scroll horizontally to February 2027.
3. Verify that February 2027 fits inside the viewport and the other examples keep their positions.

Open the matching example in the gallery. Run the case in Local and signed Server modes.

## Implementation plan

1. Present Single month, Multiple months and Disabled dates in that order. Give each example independent state.
2. Center three months in one horizontal scroll area. Keep the other examples fixed during horizontal scrolling.
3. Check both year boundaries, all twelve month choices and the year page from 2016 through 2035.
4. Run each named case at 1320 × 1000. Resize to 640 × 760 for horizontal scrolling.
5. Compare the full page with each 1141 × 1399 Kit image. Record all differences.

## Acceptance evidence

Use the [gallery cases](../checks/04-acceptance/gallery.feature) and [section measurements](../checks/04-acceptance/visuals.md).
Compare [light](../../../design/explorer-review/reference/light/11-calendar.jpg) and [dark](../../../design/explorer-review/reference/dark/11-calendar.jpg).
