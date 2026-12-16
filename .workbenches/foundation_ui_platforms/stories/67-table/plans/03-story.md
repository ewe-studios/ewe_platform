# Table — Story plan

The original plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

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

Run [all fifteen examples](../checks/04-acceptance/gallery.feature) in local and in-process server modes.
Compare [each section](../checks/04-acceptance/visuals.md) at Medium before changing sizes.
Check the selected menu item, spacing, fixed tag size and hover recovery.
Reject obsolete style and reset controls. Keep the source width check separate from the capture comparison.
