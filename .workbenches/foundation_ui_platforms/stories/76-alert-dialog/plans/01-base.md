# AlertDialog — base behavior plan

The owner approves the component review and implementation sequence on 20 December 2026. See the [gallery plan](03-story.md).

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A destructive confirmation protects my draft.
3. I choose Cancel. Verify that the confirmation closes once and my draft remains.
4. Prepare the second case. I open Close During Sync while synchronization continues.
5. I choose Close while the action is blocked. Verify that Sync in progress stays open without closing the dialog.
6. Check the Base showcase. Delete project is open. I choose Cancel. Verify that Acme Studio remains and no deletion occurs.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the pending decision and its allowed actions together in the public state transition.
2. Preserve this rule. A blocked choice never commits the destructive action.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

## Reference comparison

[Section measurements and open states](../checks/04-acceptance/visuals.md) · [Local Kit image](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Keep the Base project example separate from the gallery. Check both veto paths.
Close rejects completion. Wait, Escape and the close cross reject cancellation. No path commits a change.
