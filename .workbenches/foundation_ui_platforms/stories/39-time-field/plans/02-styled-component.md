# Plan for TimeField · Themed component

This revision awaits review. Product changes remain on hold. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the hour segment is focused.
2. I move focus to minutes.
3. Verify that the focus highlight moves to minutes and the time stays the same.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

1. Draw colon separators and equal-width digits. Give the selected segment the theme selection color.
2. Apply the focus ring to the enabled field. Keep Disabled faded and Invalid editable with a red border.
3. Check each size against the [section measurements](../checks/04-acceptance/visuals.md).
4. Record dark theme and focus observations separately. The light capture shows neither state.
