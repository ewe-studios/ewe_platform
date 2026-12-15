# Spinner — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Both icon examples represent the same task.
3. I compare both icon examples during loading. Verify that the symbols differ and both expose the same loading status.
4. Prepare the second case. The task has already announced its start.
5. The animation repeats without a task change. Verify that no additional start announcement occurs.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Spinner example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A change of icon cannot start another task.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 70-spinner](../../../design/explorer-review/reference/light/70-spinner.jpg)
