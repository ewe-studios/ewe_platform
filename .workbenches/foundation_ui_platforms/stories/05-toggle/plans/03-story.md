# Plan for Toggle gallery example

The previous plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Implementation

- Set up the fixture so the gallery is showing Preview pressed.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Preview reads clear in the detail panel.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that Preview reads clear in the detail panel.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Run [all 18 cases](../checks/04-acceptance/check.md) in both modes.
Verify [the image and section measurements](../checks/04-acceptance/visuals.md).
Check every value after each size change. Reject extra summaries, visible icon captions and separate size buttons.
