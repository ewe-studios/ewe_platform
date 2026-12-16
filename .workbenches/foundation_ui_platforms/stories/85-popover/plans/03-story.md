# Popover — gallery acceptance plan

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Popup Form contains an unsaved edit.
3. I press Escape. Verify that the form closes without submitting and Popup Form regains focus.
4. Prepare the second case. A form opens above another control.
5. I move focus outside before the form closes. Verify that the outside control keeps focus.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the Popover example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Dismissing the form cannot submit its data.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Review scope

Use the [Kit measurements and source limits](../checks/04-acceptance/visuals.md).
Run all [19 scenarios](../checks/04-acceptance/gallery.feature) locally and through the signed server.
Open a fresh story for each case. Compare exact labels, geometry and feedback.
Delay entry into Async Submenu to distinguish the two timer origins.
Record each manual check separately. Keep missing evidence open.
