# Skeleton — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The Card example has loaded its profile.
3. I inspect its reading order. Verify that the loaded content appears once without any placeholder names.
4. Prepare the second case. Profile data has yet to arrive.
5. I press Tab while only loading shapes exist. Verify that focus skips every loading shape.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Skeleton example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A loading shape never receives focus.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 67-skeleton](../../../design/explorer-review/reference/light/67-skeleton.jpg)
