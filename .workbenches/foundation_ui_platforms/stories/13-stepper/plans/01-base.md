# Plan for Stepper behavior

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so step two is active and step three permits selection.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that step three becomes active and reports zero-based index 2.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that step three becomes active and reports zero-based index 2.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Disable the group. Try another index. Verify no callback and no selection change.
