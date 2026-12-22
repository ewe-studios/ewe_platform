# Plan for Toolbar Group behavior

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so Formatting contains Bold and Italic and both are clear.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Italic becomes pressed and Bold stays clear.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Italic becomes pressed and Bold stays clear.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Check Toolbar Group in its host

Use the [feature](../features/01-base.md) and [Toolbar source](../research/01-source.md).
The [Kit view](../../../design/explorer-review/reference/light/81-toolbar.jpg) shows the initial groups.
Start with Bold and Italic clear. Activate Italic through the public control without a renderer.
Check both values. Only Italic becomes pressed.
Use Given, When and Then steps. Keep setup, input and measurement in the driver.
