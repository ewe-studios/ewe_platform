# Proposed plan for Radio Group behavior

Status: Proposed.

## Implementation

- Set up the fixture so Standard is selected and Express is enabled.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Express becomes the sole selected delivery option.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Express becomes the sole selected delivery option.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
