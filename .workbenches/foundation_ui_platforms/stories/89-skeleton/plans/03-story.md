# Skeleton — gallery acceptance plan

Product implementation remains paused. This revision awaits review.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

Check each example separately. Use the [complete gallery cases](../checks/04-acceptance/gallery.feature) for all remaining observations.

- B3. Text shows a round placeholder. I compare the two stacked Text bars. The first bar fills its column and the second spans two thirds.
- B4. Card is visible. I inspect the loading shapes. A 200-by-180-pixel media block sits above two 200-pixel bars.

## Implementation plan

Both examples stay in the loading state. Use separate fixtures for loaded profiles. Compare [measured geometry](../checks/04-acceptance/visuals.md).
Run five fresh cases per mode. Check the headings, loading layout, pulse, narrow viewport and inert Card.
Compare the [Kit images](../features/03-story.md#kit-sections-and-images) with the corresponding sections in both delivery modes.
Record each input, visible result and difference. Repeat with one incorrect observation and verify that the check fails.

## Evidence

[Source record](../research/01-source.md) · [Visual check](../checks/02-visual-reference/check.md)
