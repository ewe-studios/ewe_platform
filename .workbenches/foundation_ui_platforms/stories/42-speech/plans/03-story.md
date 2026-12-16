# Plan for Speech · Gallery story

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

Run the [eleven cases](../checks/04-acceptance/gallery.feature) against the [light layout](../checks/04-acceptance/visuals.md). Use separate drafts and a controlled audio source. Verify the exact failure message and both system availability states.

1. Set up the example so that the custom recognizer has started and shown partial text.
2. I stop the session.
3. Verify that the microphone stops and the field receives the partial phrase once.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the gallery story to the outcome in the feature.
3. Run the case and record the observed result.
