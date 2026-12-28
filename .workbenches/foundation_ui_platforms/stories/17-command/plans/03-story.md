# Plan for Command gallery example

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) on 20 December covers this audited component.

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

Run the [29 gallery cases](../features/03-story.md#scenarios) on fresh Local and signed Server desktops.
Compare the [first view](../../../design/explorer-review/reference/light/19-command.jpg) and [lower sections](../../../design/explorer-review/reference/light/19-command-page2.jpg).
Start with six sections. Add Last confirmed after a successful choice.
Check the original index for commands and the symbol for stocks. Preserve the result on Escape and disabled input.
Verify that a new stock search starts with Popular. Clear pending searches when the dialog closes.
Search for both mainland stocks by full symbol and full company name. Check the shared suffix against source order.
Compare both signed percentages and prices, including the two trailing zeros in 1482.00.

## Compare each Command section with Kit

The [audit](../../../checks/explorer-coverage/kit-audit.md) identifies a stock search in place of the full example.
Use the [section measurements](../checks/04-acceptance/visuals.md) and the [confirmed Calendar image](../../../design/explorer-review/reference/states/kit-command.png).

1. Show Inline, Dialog, Quick actions, Scrollable, Variable-height rows and Search panel in order.
2. Keep each selection independent. Show one Last confirmed section after a valid command.
3. Find Search Emoji with “smile”. Keep the original command index after filtering.
4. Focus the dialog search on entry. Leave disabled Calculator inactive.
5. Scroll the command list to Globe without moving the outer page.
6. Start stock search with Popular. Show loading for 400 milliseconds with the injected clock.
7. Clear the pending result when the user clears the query or closes the dialog.
8. Use named targets for updates. Keep the same behavior in both delivery modes.
9. Map the 29 gallery cases and five additional scenarios to executable examples.
10. Keep setup, input, clock control and measurements in the driver. Compare typed observations in named steps.
11. Record each observed result and each visual difference. Keep each unverified result open.
