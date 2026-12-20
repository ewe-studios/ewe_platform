# Plan for Button gallery example

The owner starts implementation after the golden set review. Start with the icon checks.

[![Button icon examples](../../../design/explorer-review/reference/light/10-button-page2.jpg)](../../../design/explorer-review/reference/light/10-button-page2.jpg)

Check the icon names, artwork and actions against the same example in each mode.

## Implementation

- Open Button with Size: Medium and Options above Pressed style.
- Follow the [twelve sections](../features/03-story.md#gallery-acceptance-checks) in order.
- Keep shared options and selection controls in sync. Apply Loading only to the affected examples.
- Keep application Save controls and action receipts outside this gallery.

## Info in the icon row

Use the [six icon positions](../features/03-story.md#scenarios) and the second position in the image above.
[Issue 2658](https://github.com/ewe-studios/ewe_platform/issues/2658) records a permanent spinner in that position.

The existing content renderer binds a tap action whenever it enables the button.
Use a Button method that displays the same face without a tap action or server action state.
Let the desktop host register a focus target when the passive button explicitly requests one.
Keep the normal action path for Save. Use the Disabled option to control focus.
Check that ordinary controls without actions do not gain a tab stop.

1. Open Button at Medium. Check that Info accepts focus and shows its symbol.
2. Enable Loading. Check that the spinner replaces the symbol. Keep keyboard focus available and reject activation.
3. Clear Loading. Check that the original symbol returns.
4. Enable Disabled. Check that a new focus request fails.
5. Check that Info adds no action count or receipt.

## Test

- Run the [gallery examples](../features/03-story.md#scenarios) in Local and signed Server modes.
- Compare word order, symbols, progress arcs, joined edges, sizes and the final scroll position.
- Reject repeated activation during Loading. Check that caret actions open no menu.
- Compare the [three Kit images](../research/01-source.md#reference-images). Use the [measurements](../checks/04-acceptance/visuals.md). Record missing evidence separately.

## Reference

Use the [source evidence](../research/01-source.md).

## Kit captures

- [Light top](../../../design/explorer-review/reference/light/10-button.jpg)
- [Light continuation](../../../design/explorer-review/reference/light/10-button-page2.jpg)
- [Dark top](../../../design/explorer-review/reference/dark/10-button.jpg)

## Desktop audit for issue 2776

The published gallery includes twelve sections. It also shows Save, inline controls and action receipts.
[Issue 2776](https://github.com/ewe-studios/ewe_platform/issues/2776) tracks these differences.
Use the three Kit captures above and the [measured icon examples](../features/03-story.md#scenarios).

[![Button in the light theme](../../../design/explorer-review/reference/light/10-button.jpg)](../../../design/explorer-review/reference/light/10-button.jpg)
[![Button in the dark theme](../../../design/explorer-review/reference/dark/10-button.jpg)](../../../design/explorer-review/reference/dark/10-button.jpg)

1. Keep Save in the application example. Check that a second activation during Save starts no request.
2. Restore Size and Options. Synchronize the selection group. Check single and multiple selection separately.
3. Match the Kit headings, descriptions, centered frames and order. Check the Press me shadow during press and release.
4. At 1141 pixels, check two rows of five variants. Check three, four and two outline controls in successive rows.
5. Check two dropdown rows of three controls. Show four progress buttons. Preserve joined borders during loading.
6. Check all six icon positions and the heart at each size. Check two rings and four spoke indicators during loading.
7. Compare both delivery modes. Run Button, Carousel and Date Picker for [issue 2643](https://github.com/ewe-studios/ewe_platform/issues/2643).
8. Record live image gaps separately from automated results.
