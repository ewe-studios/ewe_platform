# Skeleton — gallery acceptance plan

The owner approves this plan on 15 December 2026.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

Check each example separately. Use the [complete gallery cases](../checks/04-acceptance/gallery.feature) for all remaining observations.

- B3. Text shows a round placeholder. I compare the two adjacent bars. The first bar fills its column and the second spans two thirds.
- B4. Card is visible. I inspect the loading shapes. A 180-pixel media block sits above a full-width bar and a 200-pixel bar.

## Implementation plan

Both examples stay in the loading state. Only the base example receives profile data.
Compare the [Kit images](../features/03-story.md#kit-sections-and-images) with the corresponding sections in both delivery modes.
Record each input, visible result and difference. Repeat with one incorrect observation and verify that the check fails.

## Evidence

[Source record](../research/01-source.md) · [Visual check](../checks/02-visual-reference/check.md)
