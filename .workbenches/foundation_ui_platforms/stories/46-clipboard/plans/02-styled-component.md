# Plan for Clipboard · Themed component

The [20 December decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) approves desktop work after the [Kit audit](../../../checks/explorer-coverage/kit-audit.md).
See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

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

## Desktop audit on 21 December 2026

Track the [gallery](https://github.com/ewe-studios/ewe_platform/issues/2838) and [timed feedback](https://github.com/ewe-studios/ewe_platform/issues/2839) separately.

The [light reference](../../../design/explorer-review/reference/light/15-clipboard.jpg) shows two sections.
Use the [placement guide](../checks/04-acceptance/visuals.md), [Copy](../../../design/kit-icons/copy.svg) and [Check](../../../design/kit-icons/check.svg).
The current desktop has one file field, a Copy button and Reset.
Keep that workflow in the preview. Give the detail page its own generated value and editable address.
Compare both delivery modes with an isolated clipboard. Leave the system clipboard untouched.
Measure each accepted write and notification. Test the two controls independently at 1999 and 2000 milliseconds.
Keep a rejected action silent. Check the reference bounds and the accessible button names.
Only the light image is available for comparison.
