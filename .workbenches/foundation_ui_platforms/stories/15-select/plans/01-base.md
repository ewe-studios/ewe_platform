# Plan for Select behavior

The previous plan records approval on 15 December 2026. Product work stays paused for this revision.

## Implementation

- Set up the fixture so the open Language fixture offers Rust and shows Go as selected.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the stored value becomes Rust and the list closes.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that the stored value becomes Rust and the list closes.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Use the [section checks](../checks/04-acceptance/visuals.md) and [gallery cases](../checks/04-acceptance/gallery.feature).
Filter without confirming. Keep Go until confirmation. Reject disabled input and preserve the value after dismissal.
Keep the two interface choices independent. Store country codes separately from display names.
