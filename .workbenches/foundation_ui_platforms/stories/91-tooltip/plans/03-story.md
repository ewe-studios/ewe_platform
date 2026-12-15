# Tooltip — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The tip on Remove me is visible.
3. I remove its trigger. Verify that the tip disappears and the next control can receive focus.
4. Prepare the second case. I remove the trigger before its delay expires.
5. The removed trigger reaches its delayed opening time. Verify that no orphan hint appears.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Tooltip example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A hint requires a live trigger.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 82-tooltip](../../../design/explorer-review/reference/light/82-tooltip.jpg)
