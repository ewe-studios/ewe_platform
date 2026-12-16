# Plan for Styled Select

The previous plan records approval on 15 December 2026. Product work stays paused for this revision.

## Implementation

- Set up the fixture so Language is open with Rust selected.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the focused row and selected row have distinct indicators.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the focused row and selected row have distinct indicators.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

Use the [section checks](../checks/04-acceptance/visuals.md) and [gallery cases](../checks/04-acceptance/gallery.feature).
Check the trailing icons and selected mark separately. Verify the 280-pixel trigger, 400-pixel fruit popup and six-rem list limit.
Check the shared phone border and the long title at narrow widths.
