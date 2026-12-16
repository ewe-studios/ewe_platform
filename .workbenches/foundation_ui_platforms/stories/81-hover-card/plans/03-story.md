# HoverCard — gallery acceptance plan

The earlier plan records approval on 15 December 2026. These corrections await review. Product work stays paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Run all 22 cases in each mode. Check the five frames and eleven triggers before opening a card.
Compare exact text, six anchors, two timing pairs, early exit and the last documentation link.
[Kit light capture](../../../design/explorer-review/reference/light/33-hovercard.jpg) · [Measurements](../checks/04-acceptance/visuals.md) · [Cases](../checks/04-acceptance/gallery.feature)


1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Hover for documentation opened a card above the page.
3. I scroll inside the card. Verify that I can read the remaining documentation without moving the parent page.
4. Prepare the second case. The slow trigger is idle.
5. I leave a slow trigger before its opening delay expires. Verify that no card appears after the delay.

Run the desktop cases in Local and in-process Server modes.
Verify the external signed Server separately. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the HoverCard example with named targets. Use the same actions on each supported host.
2. Preserve this rule. The card owns its own scroll position.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
