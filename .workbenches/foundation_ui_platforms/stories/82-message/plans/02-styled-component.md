# Message — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The second message is aligned at End.
3. I reverse the reading direction. Verify that its avatar and actions move with its text to the left.
4. Prepare the second case. Two messages have distinct actions.
5. I reverse the reading direction. Verify that neither action moves to the other message.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the message and its attached file. Keep the action rules in Base.
2. Preserve this rule. A retry cannot change an unrelated draft.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[dark 45-message](../../../design/explorer-review/reference/dark/45-message.jpg) · [light 45-message-page2](../../../design/explorer-review/reference/light/45-message-page2.jpg) · [light 45-message](../../../design/explorer-review/reference/light/45-message.jpg)
