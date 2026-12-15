# AlertDialog — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Discard Draft is open over my unsaved text.
3. I choose Cancel. Verify that the prompt closes without a discard action.
4. Prepare the second case. I open Close During Sync while synchronization continues.
5. I choose Close while the action is blocked. Verify that Sync in progress stays open without closing the dialog.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the AlertDialog example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A blocked choice never commits the destructive action.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 04-alertdialog](../../../design/explorer-review/reference/light/04-alertdialog.jpg)
