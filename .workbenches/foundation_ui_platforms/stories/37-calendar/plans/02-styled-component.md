# Plan for Calendar · Themed component

Proposed revision. Product implementation remains paused. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that Single month shows December 2026 and today is 16 December.
2. I select 15 December.
3. Verify that only 15 December uses the selected style and 16 December keeps the today marker.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

1. Lay out seven Sunday-first columns. Include muted dates from both adjacent months.
2. Draw the accent behind today. Draw the primary color behind the selected date.
3. Center the icon pair and date cells at the positions in the section measurements.
4. Check both five-row and six-row months. Compare both themes at the capture size.

## Acceptance evidence

Use the [gallery cases](../checks/04-acceptance/gallery.feature) and [section measurements](../checks/04-acceptance/visuals.md).
Compare [light](../../../design/explorer-review/reference/light/11-calendar.jpg) and [dark](../../../design/explorer-review/reference/dark/11-calendar.jpg).
