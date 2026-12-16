# Notification — base behavior plan

The earlier plan records approval on 15 December 2026. These revisions await approval. Product work remains paused.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. My dialog has focus and tasks A and B each have a notice.
3. I send another notice for A. Verify that one notice remains for each task and the dialog keeps focus.
4. Prepare the second case. A task has announced cancellation.
5. The same cancellation arrives again. Verify that the task produces only one cancellation announcement.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the task key and its active notice together in the public state transition.
2. Preserve this rule. Each task key identifies at most one visible notice.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

## Comparison evidence

Use the [two local Kit captures and measurements](../checks/04-acceptance/visuals.md).
Apply the [gallery examples](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Keep host delivery, callback counts and focus checks separate from still images.

Check replacement order, hidden entries, manual removal by type and independent delivery routes before styling.
