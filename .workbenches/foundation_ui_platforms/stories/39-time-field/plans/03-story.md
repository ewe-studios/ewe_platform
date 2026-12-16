# Plan for TimeField · Gallery story

This revision awaits review. Product changes remain on hold. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that With seconds shows 09:30:00 and Disabled is visible.
2. I increment the seconds segment.
3. Verify that With seconds shows 09:30:01 and Disabled stays at 09:30.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Implementation plan

1. Start five independent fields at 09:30:00. Set the shared size to Medium.
2. Show seconds only in With seconds. Show a period only in 12-hour clock.
3. Subscribe only to Default for the value report. Apply size changes without resetting edits.
4. Use the [Kit layout](../checks/04-acceptance/visuals.md) and [action cases](../checks/04-acceptance/gallery.feature).
5. Compare Local and signed Server results separately. Record any differences before accepting the gallery.
