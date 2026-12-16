# Shimmer — gallery acceptance plan

The earlier plan records approval on 15 December 2026. These revisions await review. Product implementation stays paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Run all [twelve scenarios](../checks/04-acceptance/gallery.feature) in both modes. Follow the [visual comparison](../checks/04-acceptance/visuals.md).
Compare all ten sections in order. Reject extra controls. Replay sits below the single label.

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The first sweep has stopped.
3. I choose Replay in Play once. Verify that the highlight crosses the same label exactly once.
4. Prepare the second case. The reader requests reduced motion.
5. I request replay with reduced motion enabled. Verify that the label stays visible without movement.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the Shimmer example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Animation never replaces the label text.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
