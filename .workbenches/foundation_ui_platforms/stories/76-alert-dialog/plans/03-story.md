# AlertDialog — gallery acceptance plan

The owner approves the component review and implementation sequence on 20 December 2026. See the [gallery plan](03-story.md).

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Discard Draft is open over my unsaved text.
3. I choose Cancel. Verify that the prompt closes without a discard action.
4. Prepare the second case. I open Close During Sync while synchronization continues.
5. I choose Close while the action is blocked. Verify that Sync in progress stays open without closing the dialog.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the AlertDialog example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A blocked choice never commits the destructive action.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Reference comparison

[Section measurements and open states](../checks/04-acceptance/visuals.md) · [Local Kit image](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 39 scenarios.
The light image shows seven full groups and part of Keyboard. Compare the [ten open prompts](../checks/04-acceptance/kit/README.md) separately.

## Desktop audit for issue 2744

The published example at `1f73cad1b` opens one file confirmation. The Kit has ten sections.

![Kit gallery through the Keyboard heading](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

1. Use the [section measurements](../checks/04-acceptance/visuals.md) for the triggers, titles, messages, actions and overlays.
2. Keep the base draft and gallery actions separate. Use named targets for each example.
3. Test each gallery outcome from a fresh session in local and signed server modes.
4. Start each keyboard example on its specified button. Check the focus position after one key.
5. Check focus return, blocked dismissal, outside clicks and notifications.
6. Compare Mac captures with the visible reference. Record which checks use source evidence only.
7. Check the permission dialog width against a running Kit example before accepting that measurement.
