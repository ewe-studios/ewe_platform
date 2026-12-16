# Progress — gallery acceptance plan

The earlier plan records approval on 15 December 2026. Product implementation remains on hold for this revision.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

Check each example separately. Use the [complete gallery cases](../checks/04-acceptance/gallery.feature) for all remaining observations.

- B3. Loading is off and Value shows 75%. I press Play. Both indicators restart at zero and advance in two percentage point steps to 100%.
- B4. The two indicators show 25%. I enable Loading. Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…”.

1. Open a fresh panel in each mode. Verify Medium, 25%, both cards and the four joined controls.
2. Compare the three headings and descriptions in order. Reject missing, extra or misplaced items.
3. Check the four presets in order. Choose each separately. Return to 25% from 75%.
4. Verify both status changes and the hidden center number. Clear Loading and verify restoration.
5. Press Play at 75%. Read zero, all 50 steps and the stable final value.
6. Compare [Kit measurements](../checks/04-acceptance/visuals.md) and record each manual result separately.

## Implementation plan

The bar and circle share the value and loading state. The gallery offers no cancellation action.
Compare the [Kit images](../features/03-story.md#kit-sections-and-images) with the corresponding sections in both delivery modes.
Record each input, visible result and difference. Repeat with one incorrect observation and verify that the check fails.

## Evidence

[Source record](../research/01-source.md) · [Visual check](../checks/02-visual-reference/check.md)
