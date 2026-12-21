# Plan for Styled Slider

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so a range slider has its lower thumb at 25 and its upper thumb at 75.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the selected fill runs between the two thumbs.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the selected fill runs between the two thumbs.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Appearance checks

Use the 25–75 example for the isolated control. The gallery starts at 12–45.
Compare the rail, fill and thumb positions with [Section measurements and visual checks](../checks/04-acceptance/visuals.md).
Check both fill directions and vertical orientation. Check disabled input without moving the thumbs.
Only the light theme has reference images.
