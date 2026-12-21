# Plan for Button behavior

The original plan records approval on 15 December 2026. This revision awaits review.

## Implementation

- Set up the fixture so Save already accepted one activation and is still busy.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the action count is one and the second activation is rejected.

## Test

- Start with a fresh application fixture. Keep Save separate from the gallery.
- Observe the control through its public behavior contract without a renderer.
- Verify that the action count is one and the second activation is rejected.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
