# Plan for Styled Toolbar

The earlier plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Implementation

- Set up the fixture so the toolbar shows Document, History and Formatting groups.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that three vertical lines separate the groups and font picker without visible group names.

## Test

Compare both rows with the [light image measurements](../checks/04-acceptance/visuals.md).
Check the three accessible names and four tooltips separately.
Check both compact sizes, the restored Medium size and disabled controls.

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that three vertical lines separate the groups and font picker without visible group names.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
