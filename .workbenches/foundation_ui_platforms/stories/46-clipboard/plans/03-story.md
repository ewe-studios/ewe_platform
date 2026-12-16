# Plan for Clipboard · Gallery story

The original plan records approval on 15 December 2026. The revised plan awaits review. Product work stays paused. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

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
Run [all eleven cases](../checks/04-acceptance/gallery.feature) in both modes.
Check Default before With Input. Compare the 480-pixel field and both centered groups.
Compare exact clipboard and notification text. Reject writes during search, opening, editing and repeated activation before expiry.
