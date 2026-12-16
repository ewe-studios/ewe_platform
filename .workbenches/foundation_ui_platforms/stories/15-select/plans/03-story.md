# Plan for Select gallery example

The previous plan records approval on 15 December 2026. Product work stays paused for this revision.

## Implementation

- Set up the fixture so the Language example is open with Go selected.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the popup closes and the trigger shows Language: Rust.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes with the same fixture.
- Verify that the popup closes and the trigger shows Language: Rust.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Use the [section checks](../checks/04-acceptance/visuals.md) and [gallery cases](../checks/04-acceptance/gallery.feature).
Build nine sections in the listed order. Start with Argentina, two GPUI choices and CN.
Leave fruit, language, Disabled and Empty unset. Verify all five report lines before and after changes.
Run all 20 cases in both modes. Record each missing observation separately.
