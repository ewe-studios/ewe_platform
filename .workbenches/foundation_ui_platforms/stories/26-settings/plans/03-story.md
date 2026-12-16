# Plan for Settings gallery example

The original plan records approval on 15 December 2026. This correction awaits review. Product work stays paused.

## Implementation

- Set up the fixture so the Settings panel offers Search "update".
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the search field shows update and the visible matches include the Auto Update row.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the search field shows update and the visible matches include the Auto Update row.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).


## Corrected checks

Use [all cases](../checks/04-acceptance/gallery.feature) and [section measurements](../checks/04-acceptance/visuals.md).
Start each case in a new session. Compare all options, locks, resets, numeric bounds and link destinations.
Record each manual gap in [the review](../checks/04-acceptance/check.md).
