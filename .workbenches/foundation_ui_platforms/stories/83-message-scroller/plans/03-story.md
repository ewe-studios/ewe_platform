# MessageScroller — gallery acceptance plan

The earlier plan records approval on 15 December 2026. The revised plan awaits approval. Product work remains paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

Check each example separately. Use the [complete gallery cases](../checks/04-acceptance/gallery.feature) for all remaining observations.

- B3. I read earlier text while the response grows. I choose the down arrow in Streaming responses. The newest text comes into view and the view follows the growing reply.
- B4. Jumping to messages shows the first entry. I choose Message 9. The ninth entry appears without moving the view in Streaming responses.

## Implementation plan

Streaming responses and Jumping to messages have separate reading positions.
Compare the [Kit images](../features/03-story.md#kit-sections-and-images) with the corresponding sections in both delivery modes.
Record each input, visible result and difference. Repeat with one incorrect observation and verify that the check fails.

## Evidence

[Source record](../research/01-source.md) · [Visual check](../checks/02-visual-reference/check.md)

## Reference checks

Compare the [seven sections](../checks/04-acceptance/visuals.md) in order. Keep separate reading positions.
Run all 23 cases in both modes with fresh data. Reject changed text, extra rows and displaced reading positions.
