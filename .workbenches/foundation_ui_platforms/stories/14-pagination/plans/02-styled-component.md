# Plan for Styled Pagination

The original plan records approval on 15 December 2026. These corrections await review. Product work stays paused.

## Implementation

- Set up the fixture so page three is current in a five-page strip.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the theme marks page three as current.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the theme marks page three as current.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

Compare [button bounds, icon placement and selection](../checks/04-acceptance/visuals.md).
Test Small and Large for growth. Verify the disabled treatment on every button and both gaps.
