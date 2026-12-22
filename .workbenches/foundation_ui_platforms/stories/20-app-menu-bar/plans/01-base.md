# Plan for App Menu Bar behavior

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so File and Edit menus exist and File is open.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Edit opens and File closes.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Edit opens and File closes.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Shared menu comparison

Use the [feature](../features/01-base.md) and [Kit source](../research/01-source.md).
Kit has no capture for this menu. Use the application source for the open state.
Start with File open. Send one Right key through the public control. Check that Edit alone opens and no action runs.
Use a fresh driver without a renderer.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.
