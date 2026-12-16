# Plan for Slider behavior

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so a slider ranges from 0 to 100 in steps of 10 and is at 90.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the value stops at 100 and emits one change.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that the value stops at 100 and emits one change.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Boundary checks

Use the independent 90 to 100 fixture above. The gallery uses different limits.
Inspect the change list after each request. Expect [100] both times.
Check a decrease at zero separately. Expect no change.
