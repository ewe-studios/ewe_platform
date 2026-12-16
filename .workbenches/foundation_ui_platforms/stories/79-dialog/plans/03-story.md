# Dialog — gallery acceptance plan

The previous plan records approval on 15 December 2026. This revision awaits owner approval. Product work remains paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Open Other Dialog placed a second dialog above the first.
3. I press Escape. Verify that only Other Dialog closes and the first dialog remains.
4. Prepare the second case. The form blocks Escape.
5. I press Escape with keyboard dismissal disabled. Verify that the form stays open and Cancel remains available.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the Dialog example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Only the top dialog can accept dismissal.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Dialog evidence

Run all 30 [cases](../checks/04-acceptance/gallery.feature) on each delivery path.
Compare each state with the [visual guide](../checks/04-acceptance/visuals.md). Record missing evidence separately.
