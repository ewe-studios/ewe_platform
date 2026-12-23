# Plan for Clipboard · Gallery story

The [20 December decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) approves desktop work after the [Kit audit](../../../checks/explorer-coverage/kit-audit.md).
See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that With Input is visible and its value has changed.
2. I click the field copy action.
3. Verify that the clipboard gets the new field value and the confirmation names that value.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the gallery story to the outcome in the feature.
3. Run the case and record the observed result.

## Gallery checks

Use the [light image](../../../design/explorer-review/reference/light/15-clipboard.jpg) and [measurements](../checks/04-acceptance/visuals.md).
Run [all eleven cases](../features/03-story.md#scenarios) in both modes.
Check Default before With Input. Compare the 480-pixel field and both centered groups.
Compare exact clipboard and notification text. Reject writes during search, opening, editing and repeated activation before expiry.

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

Keep the notification separate from the two-second mark. Use the [Kit five-second timeout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/notification.rs#L903).
Check dismissal without a second write.

Verify [empty text](https://github.com/ewe-studios/ewe_platform/issues/2841) separately from a clipboard with no entry.
Verify [timed accessibility](https://github.com/ewe-studios/ewe_platform/issues/2842) by reading the notice at two seconds and again one millisecond before dismissal.
