# Plan for Clipboard · Themed component

The original plan records approval on 15 December 2026. The revised plan awaits review. Product work stays paused. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the field contains second.
2. I activate its copy action.
3. Verify that the feedback confirms second and the input still displays second.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the themed component to the outcome in the feature.
3. Run the case and record the observed result.

[Kit visual references](../research/01-source.md#reference-images)

## Feedback checks

Compare the [light image](../../../design/explorer-review/reference/light/15-clipboard.jpg) with the [section measurements](../checks/04-acceptance/visuals.md).
Measure the leading Copy icon and the trailing Copy suffix. Check the accessible name of the suffix.
Activate each by pointer and keyboard. Verify that Check replaces only the active icon for two seconds.
Record dark comparison as open until a matching Kit image exists.
