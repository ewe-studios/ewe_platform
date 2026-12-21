# Plan for Radio behavior

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so Standard is clear and enabled.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Standard becomes checked once.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Standard becomes checked once.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Count selection requests from label clicks and keyboard activation in separate fixtures.
Expect one request for a clear enabled choice. Expect zero for checked or disabled choices.
Read the [base scenarios](../features/01-base.md). Gallery state alone cannot prove action counts.
