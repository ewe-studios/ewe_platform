# Message — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Retry has keyboard focus on the failed attachment.
3. I press Enter. Verify that one retry starts and the unsent draft stays unchanged.
4. Prepare the second case. Focus is on the retry command.
5. I move past Retry without activating it. Verify that no retry starts and both messages remain.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Message example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A retry cannot change an unrelated draft.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[dark 45-message](../../../design/explorer-review/reference/dark/45-message.jpg) · [light 45-message-page2](../../../design/explorer-review/reference/light/45-message-page2.jpg) · [light 45-message](../../../design/explorer-review/reference/light/45-message.jpg)
