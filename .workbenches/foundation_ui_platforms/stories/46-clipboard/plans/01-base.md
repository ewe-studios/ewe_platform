# Plan for Clipboard · Base behavior

The [20 December decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) approves desktop work after the [Kit audit](../../../checks/explorer-coverage/kit-audit.md).
See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the current field value changes from first to second.
2. I activate copy.
3. Verify that the clipboard receives second once.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.

## Effect checks

Count writes and callbacks for each provider. Advance simulated time by 1999 milliseconds, then one more millisecond.
Reject a second write before expiry. Keep the other provider available.
Compare empty, padded and edited values from the [examples](../features/03-story.md#scenarios) without trimming.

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
