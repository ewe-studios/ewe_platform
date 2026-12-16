# Plan for Menu gallery example

The original plan records approval on 15 December 2026. These corrections await review.

## Implementation

- Set up the fixture so the menu sample has an enabled Rename row.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the action display identifies Rename and the menu closes.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the action display identifies Rename and the menu closes.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Gallery coverage

Run the [29 cases](../checks/04-acceptance/gallery.feature) on fresh Local and signed Server fixtures.
Compare the [light image](../../../design/explorer-review/reference/light/43-menu.jpg) at 1141 by 1399 pixels.
Check section order, descriptions, aligned button pairs and three stacked regions.
Check the minimum widths of Edit and Destructive Actions at 250 and 220 pixels.
Use the [acceptance check](../checks/04-acceptance/check.md) for interaction evidence.
