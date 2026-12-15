# Plan for Styled Slider

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so a range slider has its lower thumb at 25 and its upper thumb at 75.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the selected fill runs between the two thumbs.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the selected fill runs between the two thumbs.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
