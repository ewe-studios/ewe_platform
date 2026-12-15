# Bubble — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I reached the thumbs-up reaction with Tab.
3. I press Space. Verify that the reaction shows its selected state after one action.
4. Prepare the second case. The reaction starts unselected.
5. I move focus to the reaction without activating it. Verify that the selection and count stay unchanged.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Bubble example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Only activation changes the reaction count.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 09-bubble-page2](../../../design/explorer-review/reference/light/09-bubble-page2.jpg) · [light 09-bubble](../../../design/explorer-review/reference/light/09-bubble.jpg)
