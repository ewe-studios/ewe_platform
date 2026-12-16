# Plan for Styled Combobox

Product work remains paused. These revisions await owner review.

## Implementation

- Set up the fixture so the framework chooser contains a selected chip and an open list.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the chip remains readable and the result has a visible focus treatment.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the chip remains readable and the result has a visible focus treatment.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Gallery verification

Compare the closed states with both local images. Check the industry icons and selected mark after opening the list.
Keep the count separate from removable badges. Compare the centered triggers and the left edges of the four reports.

[Cases](../checks/04-acceptance/gallery.feature) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)
