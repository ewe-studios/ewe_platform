# Plan for Pagination behavior

The original plan records approval on 15 December 2026. These corrections await review. Product work stays paused.

## Implementation

- Set up the fixture so there are five pages and page five is current.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that page five remains current and no page change fires.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that page five remains current and no page change fires.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Check both endpoints and repeated selection. Reject disabled and invalid requests without a change.
Compare the exact ranges in the [gallery cases](../checks/04-acceptance/gallery.feature). Count accepted changes separately from input attempts.
