# Plan for Stepper gallery example

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so the interactive example shows step two as current.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the active marker moves to step three and prior steps show their completion state.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the active marker moves to step three and prior steps show their completion state.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Revised scope

Run the [ten independent cases](../checks/04-acceptance/gallery.feature) in both delivery modes.
Compare the [four Kit sections](../checks/04-acceptance/visuals.md) before input.
Verify each changed selection and every untouched choice. Check Disabled through Options and test Finish with pointer and keyboard.
Keep all four selections through size changes. Reject extra controls and substitute icons.
