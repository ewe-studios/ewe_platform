# Notification — styled component plan

The earlier plan records approval on 15 December 2026. These revisions await approval. Product work remains paused.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Connection unstable and Request failed are visible.
3. I compare the two titles. Verify that the warning and error have distinct icons next to their titles.
4. Prepare the second case. One task already has a visible notice.
5. I repeat its key. Verify that no second card for that key appears.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to the task key and its active notice. Keep the action rules in Base.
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

Check the four first-line icons, plain cards, wrapped groups, trailing actions and all eight stack anchors.
