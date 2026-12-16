# Notification — gallery acceptance plan

The earlier plan records approval on 15 December 2026. These revisions await approval. Product work remains paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Compare the toolbar, eleven ordered groups, descriptions and button bounds.
3. Exercise every type, title, key, limit and placement. Repeat A after B and check the newest item.
4. Compare Retry, body click and Close. Record each callback and dismissal.
5. Check both delivery destinations, formatted content and repeated manual dismissal.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the Notification example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Each task key identifies at most one visible notice.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Comparison evidence

Use the [two local Kit captures and measurements](../checks/04-acceptance/visuals.md).
Apply the [gallery examples](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Keep host delivery, callback counts and focus checks separate from still images.
