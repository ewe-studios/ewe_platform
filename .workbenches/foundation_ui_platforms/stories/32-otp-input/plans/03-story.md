# Plan for OtpInput · Gallery story

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that Masked is off and only 01 remains in the three-pair example.
2. I type 2 in the grouped code.
3. Verify that the second pair starts with 2 and the disabled code stays 123456.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Verification steps

1. Run the [15 scenarios](../checks/04-acceptance/gallery.feature) separately in Local and signed Server modes.
2. Compare the [Kit anchors](../checks/04-acceptance/visuals.md) before interacting.
3. Record each missing target, mismatch and manual result. Keep the count-only workflow separate.

[Light Kit image](../../../design/explorer-review/reference/light/50-otpinput.jpg)

## Implementation plan

Keep five independent fields. Apply the shared mask to all five and the selected size to four.
Subscribe only to Default completion. Preserve the last report across partial edits.
Run Local and in-process Server desktop checks. Collect separate external signed Server evidence.
