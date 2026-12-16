# Plan for Toggle behavior

The previous plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Implementation

- Set up the fixture so Preview is pressed and Favorite is off.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Favorite becomes pressed and Preview stays pressed.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Favorite becomes pressed and Preview stays pressed.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Activate Favorite twice. Verify pressed and then clear. Check Preview after each action.
Use [the selection cases](../checks/04-acceptance/gallery.feature) to distinguish independent and single choices.
