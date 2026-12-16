# Image plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Test plan

Check each example separately. Use the [complete gallery cases](../checks/04-acceptance/gallery.feature) for all remaining observations.

- B4. The remote illustration has loaded. I inspect the artwork. A blue Python square appears left of a gold Rust circle with construction lines.
- B5. The 480 by 180 pixel frame is visible. I inspect the frame. The centered illustration measures 96 pixels high and retains its proportions.

Use [the measured reference](../checks/04-acceptance/visuals.md) and [the Kit image](../../../design/explorer-review/reference/light/35-image.jpg).
Run each case in Local and signed Server modes from a fresh filtered gallery.

1. Click Image. Compare the exact source and file fingerprint. Reject the search icon, missing image and chart controls.
2. Start at 1141 × 1399. Resize to 640 × 760. Record proportions, center and containment.
3. Start with the verified 640 × 760 view. Resize to 1320 × 1000. Record proportions, center and containment.
4. Open with Enter. Compare both headings and descriptions in order and check their left alignment.
5. Check frame edges, corners and centers. Compare the symbols and guides with the capture.

Product implementation remains on hold.

## Implementation plan

The gallery shows one image. Image navigation belongs to the separate application example.
Compare the [Kit images](../features/03-story.md#kit-sections-and-images) with the corresponding sections in both delivery modes.
Record each input, visible result and difference. Repeat with one incorrect observation and verify that the check fails.

## Evidence

[Source record](../research/01-source.md) · [Visual check](../checks/02-visual-reference/check.md)
