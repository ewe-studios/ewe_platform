# Plan for Toolbar behavior

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.
Use the [Kit image](../../../design/explorer-review/reference/light/81-toolbar.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Check the toolbar query and the command query separately. Verify focus after each choice.

## Implementation

- Set up the fixture so Bold is clear and a font picker has a selected value.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Bold becomes pressed and the font stays selected.

## Test

Start with Inter and only B pressed. Clear B before the scenario.
Check that I and U stay clear. Test independent changes to each format.
Move focus in both directions across the row. Check wrapping without activation.

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Bold becomes pressed and the font stays selected.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
