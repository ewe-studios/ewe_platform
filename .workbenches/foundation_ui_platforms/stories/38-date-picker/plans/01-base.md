# Plan for DatePicker · Base behavior

This revision awaits owner review. Product work stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the draft has the start date 29 February 2028.
2. I choose 3 March as the end date.
3. Verify that the second choice emits one ordered range. Check that the first choice emits nothing.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Evidence

Compare [the first view](../../../design/explorer-review/reference/light/21-datepicker.jpg) and [the lower view](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg).
Use the [23 gallery cases](../checks/04-acceptance/gallery.feature) and the [desktop fixture](../checks/04-acceptance/check.md).
Check Local and signed Server independently.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.
