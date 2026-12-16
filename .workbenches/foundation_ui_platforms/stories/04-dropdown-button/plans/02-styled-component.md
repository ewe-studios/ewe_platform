# Plan for Styled Dropdown Button

The original plan records approval on 15 December 2026. Product work remains paused during this review.

## Implementation

- Set up the fixture so the Export split button is visible.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the primary label and the arrow remain visually distinct.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the primary label and the arrow remain visually distinct.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Acceptance review

Measure the joined halves, frame padding, caret sizes and centers. Compare primary, outline and ghost surfaces.
Check the shared ghost hover, selection, focus and disabled states. Compare Large and Compact with Medium.
Use the [gallery cases](../checks/04-acceptance/gallery.feature) and [Kit comparison](../checks/04-acceptance/visuals.md).
