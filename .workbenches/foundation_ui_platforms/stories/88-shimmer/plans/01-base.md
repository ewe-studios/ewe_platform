# Shimmer — base behavior plan

The earlier plan records approval on 15 December 2026. These revisions await review. Product implementation stays paused.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Keep the initial single sweep separate from the repeating labels. Each Replay changes only the single sweep identity.
Check the four-second cycle counts and both directions. Suppress motion when the reader requests it.

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A label has completed its single sweep.
3. I request one replay. Verify that one new sweep starts and then stops.
4. Prepare the second case. The reader requests reduced motion.
5. I request replay with reduced motion enabled. Verify that the label stays visible without movement.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the label and its replay count together in the public state transition.
2. Preserve this rule. Animation never replaces the label text.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
