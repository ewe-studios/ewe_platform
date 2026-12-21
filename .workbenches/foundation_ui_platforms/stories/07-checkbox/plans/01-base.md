# Plan for Checkbox behavior

The original plan records approval on 15 December 2026. The revised checks await review. Product work remains on hold.

## Implementation

- Set up the fixture so only README.md is checked among README.md, Cargo.toml and main.rs.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that all three files and All files become checked.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that all three files and All files become checked.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Compare [light](../../../design/explorer-review/reference/light/14-checkbox.jpg) and [dark](../../../design/explorer-review/reference/dark/14-checkbox.jpg) against the [visual checks](../checks/04-acceptance/visuals.md).
Check all eight file transitions. Verify each child and the parent after each action. Reject disabled input without a change.
