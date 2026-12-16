# Plan for Toolbar gallery example

The earlier plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Implementation

- Set up the fixture so Bold is pressed and the Market list is open.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Bold stays pressed and the Market trigger shows Hong Kong.

## Test

Run all [17 cases](../checks/04-acceptance/gallery.feature) in Local and in-process Server windows.
Compare both frames with the [original Kit capture and measurements](../checks/04-acceptance/visuals.md).
Record external signed Server results separately. Keep all unverified outcomes open.

- Start with a fresh fixture and confirm the starting state.
- Check the font, format states, order status and independent Search field after each change.
- Verify that Bold stays pressed and the Market trigger shows Hong Kong.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
