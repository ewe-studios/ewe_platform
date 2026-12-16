# Plan for Command gallery example

The owner approved the earlier plan on 15 December 2026. The revised plan awaits review.

## Implementation

- Set up the fixture so the inline command example shows Calendar as a result.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the gallery shows section 0, row 0 under Last confirmed.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the gallery shows section 0, row 0 under Last confirmed.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Run the [27 cases](../checks/04-acceptance/gallery.feature) on fresh Local and signed Server desktops.
Compare the [first view](../../../design/explorer-review/reference/light/19-command.jpg) and [lower sections](../../../design/explorer-review/reference/light/19-command-page2.jpg).
Start with six sections. Add Last confirmed after a successful choice.
Check the original index for commands and the symbol for stocks. Preserve the result on Escape and disabled input.
Verify that a new stock search starts with Popular. Clear pending searches when the dialog closes.
Search for both mainland stocks by full symbol and full company name. Check the shared suffix against source order.
Compare both signed percentages and prices, including the two trailing zeros in 1482.00.
