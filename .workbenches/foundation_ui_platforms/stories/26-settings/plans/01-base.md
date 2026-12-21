# Plan for Settings behavior

The original plan records approval on 15 December 2026. This correction awaits review. Product work stays paused.

## Implementation

- Set up the fixture so the settings fixture exposes Auto Update in Updates.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Software Update opens Updates and highlights Auto Update without moving keyboard focus.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Software Update opens Updates and highlights Auto Update without moving keyboard focus.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).


## Corrected checks

Select Auto Update by its key. Clear a query that hides it. Keep the initiating focus and both switch values.
Ignore unknown keys. Match titles, descriptions and keywords without case sensitivity.
