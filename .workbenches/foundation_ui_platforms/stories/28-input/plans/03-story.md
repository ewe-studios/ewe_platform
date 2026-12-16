# Plan for Input · Gallery story

This revision awaits owner review. Product implementation stays paused. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Phone mask example is open.
2. I type 4155550198.
3. Verify that the readouts show (415)-555-0198 and 4155550198.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Implementation plan

1. Use the [23 cases](../checks/04-acceptance/gallery.feature) and [visual criteria](../checks/04-acceptance/visuals.md).
2. Render all 18 sections in order. Keep List selection, Completion and context commands independent.
3. Check each outcome in Local and signed Server modes. Record failures separately from visual observations.
## Named acceptance checks

Use the [visual specification](../checks/04-acceptance/visuals.md) for all 18 sections.
Run the [23 gallery cases](../checks/04-acceptance/gallery.feature) in each mode.
The revised checks await execution. Earlier results do not verify these cases.
