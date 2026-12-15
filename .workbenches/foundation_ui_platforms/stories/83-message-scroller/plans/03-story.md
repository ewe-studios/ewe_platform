# MessageScroller — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Stream response is running while I read Message 9.
3. I choose Latest. Verify that the view follows the growing response at the end.
4. Prepare the second case. I am reading message nine during a stream.
5. Another part arrives before I choose Latest. Verify that the view stays on message nine.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the MessageScroller example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Only a request to follow can move a reader away from an earlier row.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 46-messagescroller-page2](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg) · [light 46-messagescroller](../../../design/explorer-review/reference/light/46-messagescroller.jpg)
