# Plan for Settings gallery example

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

## Implementation

- Set up the fixture so the Settings panel offers Search "update".
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the search field shows update and the visible matches include the Auto Update row.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the search field shows update and the visible matches include the Auto Update row.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).


## Corrected checks

Use [all cases](../features/03-story.md#scenarios) and [section measurements](../checks/04-acceptance/visuals.md).
Start each case in a new session. Compare all options, locks, resets, numeric bounds and link destinations.
Record each manual gap in [the review](../checks/04-acceptance/check.md).

## Desktop comparison

The example omits section navigation and search.
Compare the [Kit page](../../../design/explorer-review/reference/light/62-settings.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Use the [audit](../../../checks/explorer-coverage/kit-audit.md) and [gallery examples](../features/03-story.md#scenarios).

1. Open General. Compare Appearance, Font and Other with the section measurements.
2. Reveal Line Height and Auto Update. Check the row tint, scroll position and focus on the trigger.
3. Search for update and clear it. Preserve unrelated choices and the selected font.
4. Check each reset and external command separately. Record the requested destination in the driver.
5. Start each case with a visible gallery. Use named targets and check local and signed server views.
6. Keep setup, input and measurements in the driver. Compare observations only in explicit Then steps.
7. Record the result of each example. Keep missing platform evidence open.
