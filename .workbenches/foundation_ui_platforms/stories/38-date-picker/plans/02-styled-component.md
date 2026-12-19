# Plan for DatePicker · Themed component

This revision awaits owner review. Product work stays paused. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Foundation application fixture test plan

1. Set up the example so that the range draft contains only 29 February 2028.
2. Inspect the calendar footer.
3. Verify that the first date is marked and Confirm is unavailable.

Check the marked first date and the Confirm control in the [Foundation confirmation cases](../checks/04-acceptance/confirmation.feature).
Record the runtime result separately. Runtime proof is pending.

## Kit gallery test plan

Check that the first date keeps the field prompt and the second date closes the picker.

Inspect the themed rendering against the source record. Measure all eleven fields at both widths. Check the trailing icon after clearing Default. Only light captures exist.

## Evidence

Compare [the first view](../../../design/explorer-review/reference/light/21-datepicker.jpg) and [the lower view](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg).
Use the [23 gallery cases](../checks/04-acceptance/gallery.feature) and the [desktop fixture](../checks/04-acceptance/check.md).
Check Local and signed Server independently.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the themed component to the outcome in the feature.
3. Run the case and record the observed result.

[Kit visual references](../research/01-source.md#reference-images)
