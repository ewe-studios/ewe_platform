# Progress — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The design-assets.zip upload is running.
3. I cancel the upload. Verify that the named status reports cancellation and the value stops advancing.
4. Prepare the second case. The upload previously reported 60 percent.
5. The upload switches to an unknown duration. Verify that neither shape reports a numeric value.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Progress example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A task without a known value exposes no percentage.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 53-progress](../../../design/explorer-review/reference/light/53-progress.jpg)
