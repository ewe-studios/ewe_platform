# Popup — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A leading corner anchors a popup near the window edge.
3. I open the popup. Verify that its content fits within the available window.
4. Prepare the second case. The anchor touches the right edge.
5. I request placement at the clipped corner. Verify that the adjusted panel keeps its commands inside the window.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the anchor and the available window area together in the public state transition.
2. Preserve this rule. The adjusted position preserves access to the commands.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
