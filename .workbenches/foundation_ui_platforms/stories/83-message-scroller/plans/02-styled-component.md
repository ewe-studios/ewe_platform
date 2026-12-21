# MessageScroller — styled component plan

The earlier plan records approval on 15 December 2026. The revised plan awaits approval. Product work remains paused.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The last reply is growing.
3. I scroll away from the latest reply during a stream. Verify that the jump button appears without covering the current text.
4. Prepare the second case. The conversation has no messages.
5. I inspect the empty view. Verify that no jump target points to a missing message.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to the conversation and its visible row. Keep the action rules in Base.
2. Preserve this rule. Only a request to follow can move a reader away from an earlier row.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Reference checks

Compare the [seven sections](../checks/04-acceptance/visuals.md) in order. Keep separate reading positions.
Check the frame ratios, action gaps, button shapes and clipped rows. Compare the two light captures separately.
