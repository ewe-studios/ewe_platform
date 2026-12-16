# Plan for DatePicker · Gallery story

This revision awaits owner review. Product work stays paused. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Empty range draft starts on 29 February 2028.
2. I choose 3 March 2028.
3. Verify that the picker closes and the field displays both dates.

Open the matching example in the gallery. Check every section, preset, disabled boundary, time edit and birthday limit. Repeat the range case in preview.

## Evidence

Compare [the first view](../../../design/explorer-review/reference/light/21-datepicker.jpg) and [the lower view](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg).
Use the [23 gallery cases](../checks/04-acceptance/gallery.feature) and the [desktop fixture](../checks/04-acceptance/check.md).
Check Local and signed Server independently.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the gallery story to the outcome in the feature.
3. Run the case and record the observed result.
