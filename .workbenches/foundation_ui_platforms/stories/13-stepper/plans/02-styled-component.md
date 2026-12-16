# Plan for Styled Stepper

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so the first step is complete and the second is active.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the first two circles share the primary fill and keep numbers 1 and 2.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the first two circles share the primary fill and keep numbers 1 and 2.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

Check [sizes, connectors and fill rules](../checks/04-acceptance/visuals.md) for all four groups.
Verify that extra small hides marker content and keeps captions.
