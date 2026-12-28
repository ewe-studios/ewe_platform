# Plan for Context Menu behavior

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so two named targets offer different context actions.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that only the second target menu opens.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that only the second target menu opens.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Shared menu comparison

Use the [feature](../features/01-base.md) and [Kit source](../research/01-source.md).
The [Menu image](../../../design/explorer-review/reference/light/43-menu.jpg) shows the triggers. Use the source for open states.
Register two independent targets. Request the second context menu through the public control. Check the open target and the inactive first target.
Use a fresh driver without a renderer.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.
