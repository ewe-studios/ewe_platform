# Table — Story plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

## Test plan

1. Set up this case. Default shows seven invoices and Bordered repeats the first six.
2. Compare INV001 in both sections.
3. Verify the result. Both show Credit Card and $250.00. Only Bordered labels the Method column.
4. Set up the second case. The Default section lists seven invoices.
5. Inspect the footer.
6. Verify the result. The footer displays $2,250.00 at the right edge.
7. Changing size preserves the invoice order.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)

Run [all fifteen examples](../features/03-story.md#scenarios) in local and in-process server modes.
Compare [each section](../checks/04-acceptance/visuals.md) at Medium before changing sizes.
Check the selected menu item, spacing, fixed tag size and hover recovery.
Reject obsolete style and reset controls. Keep the source width check separate from the capture comparison.

## Desktop comparison

The single file row omits the invoice summary.
Compare the [Kit page](../../../design/explorer-review/reference/light/74-table.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Use the [audit](../../../checks/explorer-coverage/kit-audit.md) and [gallery examples](../features/03-story.md#scenarios).

1. Show seven invoices in Default and six in Bordered. Keep their original order.
2. Compare the merged Status heading with the separate Method heading. Right-align the $2,250.00 total.
3. Compare alternating backgrounds. Move between rows in different tables and check hover recovery.
4. Change all sizes and retain the status tag size. Keep a multiline method in its invoice.
5. Start each case with a visible gallery. Use named targets and check local and signed server views.
6. Keep setup, input and measurements in the driver. Compare observations only in explicit Then steps.
7. Record the result of each example. Keep missing platform evidence open.
