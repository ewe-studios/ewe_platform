# GroupBox — Story plan

The previous plan records approval on 15 December 2026. These corrections await review.

## Test plan

1. Run all [12 cases](../checks/04-acceptance/gallery.feature) locally and through the signed server.
2. Compare every value before and after input. Check both save buttons for unwanted effects.
3. Check keyboard selection separately from pointer selection. Compare the [Kit capture](../../../design/explorer-review/reference/light/32-groupbox.jpg).

## Implementation plan

Bind each setting to its own input. Leave both save buttons without save handlers. Keep the gallery theme independent.
Record results against [the feature](../features/03-story.md).
