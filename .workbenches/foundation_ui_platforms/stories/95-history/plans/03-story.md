# History — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I have undone two grouped editor changes.
3. I choose Redo. Verify that both changes return in their original order.
4. Prepare the second case. I undo two grouped changes.
5. I make a new edit after undo. Verify that Redo cannot restore the abandoned changes.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the History example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A new branch excludes all abandoned forward entries.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 28-editor](../../../design/explorer-review/reference/light/28-editor.jpg)
