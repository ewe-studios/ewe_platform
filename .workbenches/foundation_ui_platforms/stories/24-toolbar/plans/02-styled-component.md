# Plan for Styled Toolbar

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.
Use the [Kit image](../../../design/explorer-review/reference/light/81-toolbar.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Check the toolbar query and the command query separately. Verify focus after each choice.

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
