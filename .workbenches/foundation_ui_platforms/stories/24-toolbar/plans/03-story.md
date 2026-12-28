# Plan for Toolbar gallery example

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

## Implementation

- Set up the fixture so Bold is pressed and the Market list is open.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Bold stays pressed and the Market trigger shows Hong Kong.

## Test

Run all [17 cases](../features/03-story.md#scenarios) in Local and in-process Server windows.
Compare both frames with the [original Kit capture and measurements](../checks/04-acceptance/visuals.md).
Record external signed Server results separately. Keep all unverified outcomes open.

- Start with a fresh fixture and confirm the starting state.
- Check the font, format states, order status and independent Search field after each change.
- Verify that Bold stays pressed and the Market trigger shows Hong Kong.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Desktop comparison

The existing toolbar omits the second row and several independent controls.
Compare the [Kit page](../../../design/explorer-review/reference/light/81-toolbar.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Use the [audit](../../../checks/explorer-coverage/kit-audit.md) and [gallery examples](../features/03-story.md#scenarios).

1. Show Default and Mixed controls. Check both arrow directions at the boundaries.
2. Set Bold, select Georgia and choose Hong Kong. Verify that each selection persists.
3. Search for fill and confirm Filled. Keep the command search separate from the toolbar query.
4. Compare icon identities, sizes and keyboard focus. Check that disabled controls reject actions.
5. Start each case with a visible gallery. Use named targets and check local and signed server views.
6. Keep setup, input and measurements in the driver. Compare observations only in explicit Then steps.
7. Record the result of each example. Keep missing platform evidence open.
