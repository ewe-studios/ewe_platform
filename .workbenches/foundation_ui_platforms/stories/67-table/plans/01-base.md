# Table — Base plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.
Use the [Kit image](../../../design/explorer-review/reference/light/74-table.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Check the requested Invoice widths of 150 and 100 pixels separately from the visible spacing of 100 pixels.

## Test plan

1. Set up this case. In Default, the Status header spans status and payment method.
2. Lay out the header and body.
3. Verify the result. INV001 keeps Paid and Credit Card in the two cells under Status.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).

Check all five Default cells and four Bordered cells against [the invoice data](../features/03-story.md#scenarios).
Check the header spans and footer spans separately. Reject an extra status cell or seventh Bordered invoice.
