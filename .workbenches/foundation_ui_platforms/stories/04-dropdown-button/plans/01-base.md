# Plan for Dropdown Button behavior

The original plan records approval on 15 December 2026. Product work remains paused during this review.

## Implementation

- Set up the fixture so Export offers a primary action and an arrow.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the alternatives open and no primary Export action fires.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that the alternatives open and no primary Export action fires.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Acceptance review

Check that each arrow opens only its own commands. Cancel without changing the previous result.
Check both disabled halves. Keep the Save arrow available during Loading.
Use the [gallery cases](../checks/04-acceptance/gallery.feature) and [Kit comparison](../checks/04-acceptance/visuals.md).
