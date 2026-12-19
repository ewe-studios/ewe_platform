# Plan for DatePicker · Base behavior

This revision awaits owner review. Product work stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Foundation application fixture test plan

1. Set up the example so that the draft has the start date 29 February 2028.
2. Choose 3 March as the end date.
3. Verify that the draft contains both endpoints in date order.

Check the draft and emitted effects in the [Foundation confirmation cases](../checks/04-acceptance/confirmation.feature).
Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.
Record the runtime result separately. Runtime proof is pending.

## Kit gallery test plan

Check that the first date emits no change. Check that the second date emits one ordered range.

## Evidence

Compare [the first view](../../../design/explorer-review/reference/light/21-datepicker.jpg) and [the lower view](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg).
Use the [23 gallery cases](../checks/04-acceptance/gallery.feature) and the [desktop fixture](../checks/04-acceptance/check.md).
Check Local and signed Server independently.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.
