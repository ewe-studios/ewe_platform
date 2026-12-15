# Sheet — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The end sheet is open in the current reading direction.
3. I choose Cancel. Verify that the opener regains focus after each close.
4. Prepare the second case. A sheet blocks backdrop dismissal.
5. I press the backdrop with overlay dismissal disabled. Verify that the sheet remains open.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Sheet example with named targets. Use the same actions on each supported host.
2. Preserve this rule. The sheet keeps the same opener across direction changes.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 64-sheet](../../../design/explorer-review/reference/light/64-sheet.jpg)
