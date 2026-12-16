# Plan for Combobox gallery example

Product work remains paused. These revisions await owner review.

## Implementation

- Set up the fixture so Maximum selections shows React and Angular.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that React and Angular remain selected.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and in-process Server modes for all 34 examples.
- Verify that React and Angular remain selected.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Gallery verification

Open a fresh Combobox panel for each case in Local and in-process Server modes.
Check the full row order, disabled and checked states, trigger content and report after each action.
Compare both scroll positions. Keep the four reports independent.

[Cases](../checks/04-acceptance/gallery.feature) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)
