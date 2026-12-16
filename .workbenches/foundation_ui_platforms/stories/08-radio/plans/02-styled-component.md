# Plan for Styled Radio

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so the Standard radio has focus and is checked.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that Standard shows both a contrasting Check inside a filled circle and a visible focus indicator.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that Standard shows both a contrasting Check inside a filled circle and a visible focus indicator.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

Compare all four diameters and label sizes with the [visual checks](../checks/04-acceptance/visuals.md).
Verify an empty enabled circle, a disabled circle and a checked circle in each size.
Move focus by keyboard. Check the separate focus outline and the position of the Check.
