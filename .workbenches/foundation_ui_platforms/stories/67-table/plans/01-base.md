# Table — Base plan

The original plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Test plan

1. Set up this case. In Default, the Status header spans status and payment method.
2. Lay out the header and body.
3. Verify the result. INV001 keeps Paid and Credit Card in the two cells under Status.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).

Check all five Default cells and four Bordered cells against [the invoice data](../checks/04-acceptance/gallery.feature).
Check the header spans and footer spans separately. Reject an extra status cell or seventh Bordered invoice.
