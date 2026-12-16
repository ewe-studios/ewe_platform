# Plan for Switch behavior

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so a labeled switch is off and enabled.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the setting changes to on and emits one change.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that the setting changes to on and emits one change.
- Record the input path and observed result. Keep the result pending until the check runs.

- Repeat from on and expect one request for off.
- Try a disabled control in both states. Expect no request and no value change.
- Confirm that the application supplies the next checked value.

## Reference

Use the [source evidence](../research/01-source.md).
