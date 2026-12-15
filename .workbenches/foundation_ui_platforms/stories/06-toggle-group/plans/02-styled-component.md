# Plan for Styled Toggle Group

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so Bold and Italic are pressed in the joined format group.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that Italic keeps its pressed treatment and the joined edges stay aligned.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that Italic keeps its pressed treatment and the joined edges stay aligned.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
