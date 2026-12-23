# Plan for Menu gallery example

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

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

Run the [29 cases](../features/03-story.md#scenarios) on fresh Local and signed Server fixtures.
Compare the [light image](../../../design/explorer-review/reference/light/43-menu.jpg) at 1141 by 1399 pixels.
Check section order, descriptions, aligned button pairs and three stacked regions.
Check the minimum widths of Edit and Destructive Actions at 250 and 220 pixels.
Use the [acceptance check](../checks/04-acceptance/check.md) for interaction evidence.

## Desktop comparison

One shared menu omits the three context regions.
Compare the [Kit page](../../../design/explorer-review/reference/light/43-menu.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Use the [audit](../../../checks/explorer-coverage/kit-audit.md) and [gallery examples](../features/03-story.md#scenarios).

1. Open Edit and Destructive Actions. Compare their widths, order and disabled entries.
2. Open each context region separately. Follow nested menus through Deepest and select Leaf 2.
3. Compare the five-row and 100-row menus. After scrolling, open More 99 and check the duplicate Item 99 command.
4. Change the check position three times. Verify the same position across menus.
5. Start each case with a visible gallery. Use named targets and check local and signed server views.
6. Keep setup, input and measurements in the driver. Compare observations only in explicit Then steps.
7. Record the result of each example. Keep missing platform evidence open.
