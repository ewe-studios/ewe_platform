# Plan for Menu behavior

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so Search is bound to one action in the menu and shortcut map.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that both paths emit the same named action exactly once.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that both paths emit the same named action exactly once.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
