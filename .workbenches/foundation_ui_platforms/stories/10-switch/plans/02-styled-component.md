# Plan for Styled Switch

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so an on switch and an off switch are visible.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that their thumb positions distinguish on from off.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that their thumb positions distinguish on from off.
- Record the input path and observed result. Keep the result pending until the check runs.

- Compare [all four sizes](../checks/04-acceptance/visuals.md) and the two-pixel thumb inset.
- Check the leading track beside wrapped text. Compare neutral, green, red and faded tracks in both themes.
- Reject clipped labels, extra icons and a thumb that fades with the track.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
