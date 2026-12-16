# Plan for Command behavior

The owner approved the earlier plan on 15 December 2026. The revised plan awaits review.

## Implementation

- Set up the fixture so the query calc matches disabled Calculator.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the application receives no command action.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that the application receives no command action.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Filter by label and both alternate names, smile and icon. Keep source indices when rows disappear.
Verify that Enter on calc sends no event. Confirm smile and expect section 0, row 1.
