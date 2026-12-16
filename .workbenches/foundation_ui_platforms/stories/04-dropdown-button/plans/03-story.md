# Plan for Dropdown Button gallery example

The original plan records approval on 15 December 2026. Product work remains paused during this review.

## Implementation

- Set up the fixture so the Export alternatives are open.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the alternatives close and the last action display stays unchanged.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the alternatives close and the last action display stays unchanged.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Acceptance review

Run all 25 examples in Local and signed Server modes. Use a fresh gallery per example.
Check each of the nine command results and menu closure. Compare the five options and four sizes.
Use the [gallery cases](../checks/04-acceptance/gallery.feature) and [Kit comparison](../checks/04-acceptance/visuals.md).
