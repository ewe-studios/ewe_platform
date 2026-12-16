# Plan for Styled Kbd

The original plan records approval on 15 December 2026. The revised checks await review. Product work remains paused.

## Implementation

- Set up the fixture so the outlined Enter hint appears beside the plain Enter hint.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that only the outlined hint has a border.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that only the outlined hint has a border.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Visible states

Compare all eight plain hints with the [Kit measurements](../checks/04-acceptance/visuals.md).
Outline both letter shortcuts and Enter in the second group. Keep their text unchanged.
In Label, outline only Enter / Tab. Preserve the range and both arrows.
Check the muted fill, one-pixel borders, centered text and complete hints after wrapping.
