# Plan for Combobox behavior

Product work remains paused. These revisions await owner review.

## Implementation

- Set up the fixture so the choices are Rust, Ruby and Go.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that Rust and Ruby remain available and Go is filtered out.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that Rust and Ruby remain available and Go is filtered out.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Gallery verification

Filter without changing the stored selection. Confirm the only match with Enter.
Keep Astro when Escape cancels the Remix search. Reject unavailable rows and a third choice.
Allow a replacement after removal. Keep pinned checks independent of the stored choice.

[Cases](../checks/04-acceptance/gallery.feature) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)
