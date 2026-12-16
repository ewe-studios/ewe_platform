# Progress — gallery acceptance plan

The owner approves this plan on 15 December 2026.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

Check each example separately. Use the [complete gallery cases](../checks/04-acceptance/gallery.feature) for all remaining observations.

- B3. Loading is off and Value shows 75%. I press Play. Both indicators restart at zero and advance in two percentage point steps to 100%.
- B4. The two indicators show 25%. I enable Loading. Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…”.

## Implementation plan

The bar and circle share the value and loading state. The gallery offers no cancellation action.
Compare the [Kit images](../features/03-story.md#kit-sections-and-images) with the corresponding sections in both delivery modes.
Record each input, visible result and difference. Repeat with one incorrect observation and verify that the check fails.

## Evidence

[Source record](../research/01-source.md) · [Visual check](../checks/02-visual-reference/check.md)
