# Attachment — gallery acceptance plan

The prior plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

1. Run the [55 gallery examples](../checks/04-acceptance/gallery.feature) with fresh Local and signed Server fixtures.
2. Compare the [five sections](../checks/04-acceptance/visuals.md) with the three Kit images.
3. Check every message and verify unchanged sample states after retry and removal.
4. Compare both preview actions independently. Reject duplicate feedback.
5. Scroll both axes. Check clipped content, hover controls and all four sizes.

## Implementation plan

1. Keep fixed gallery samples separate from draft commands.
2. Use named controls for each item, status, action and notification.
3. Keep nested actions independent of the card click.
4. Repeat each case and inspect the remaining visual details in both themes.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
