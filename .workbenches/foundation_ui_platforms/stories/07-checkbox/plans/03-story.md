# Plan for Checkbox gallery example

The original plan records approval on 15 December 2026. The revised checks await review. Product work remains on hold.

## Implementation

- Set up the fixture so Product updates is clear and Remember this device is checked.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Product updates becomes checked with one action and Remember this device remains checked.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that Product updates becomes checked with one action and Remember this device remains checked.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Compare [light](../../../design/explorer-review/reference/light/14-checkbox.jpg) and [dark](../../../design/explorer-review/reference/dark/14-checkbox.jpg) against the [visual checks](../checks/04-acceptance/visuals.md).
Run the [gallery cases](../checks/04-acceptance/gallery.feature) in Local and in-process Server modes. Compare all five sections in order. Check keyboard focus, help clicks, the last line and the separate link. Reject changes to unrelated options.
