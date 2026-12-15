# Plan for Styled Native Menu

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so a supported host shows a native menu with checked and disabled items.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the host marks the checked item and dims the disabled one.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the host marks the checked item and dims the disabled one.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
