# Plan for Styled Command

The owner approved the earlier plan on 15 December 2026. The revised plan awaits review.

## Implementation

- Set up the fixture so the command list shows Calendar and disabled Calculator.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that Calendar shows visible focus and Calculator shows the disabled treatment.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that Calendar shows visible focus and Calculator shows the disabled treatment.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

Measure the four embedded palettes and the list viewport against the [layout examples](../features/02-styled-component.md).
Check icon order, the check mark, shortcut alignment and the muted Calculator text.
Compare the compact row with the expanded row and its detail. Verify that the empty stock message sits below Search.
