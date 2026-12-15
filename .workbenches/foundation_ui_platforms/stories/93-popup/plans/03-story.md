# Popup — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The window has limited space on one side.
3. I open the Boundary example beside the window edge. Verify that the panel adjusts its position and its commands remain reachable.
4. Prepare the second case. The anchor touches the right edge.
5. I request placement at the clipped corner. Verify that the adjusted panel keeps its commands inside the window.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Popup example with named targets. Use the same actions on each supported host.
2. Preserve this rule. The adjusted position preserves access to the commands.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 52-popover](../../../design/explorer-review/reference/light/52-popover.jpg)
