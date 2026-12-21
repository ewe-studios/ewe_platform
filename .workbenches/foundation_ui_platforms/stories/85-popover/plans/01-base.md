# Popover — base behavior plan

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A form opens from a focused trigger.
3. I dismiss the form from inside. Verify that focus returns to the trigger.
4. Prepare the second case. A form opens above another control.
5. I move focus outside before the form closes. Verify that the outside control keeps focus.
6. Check the Base showcase. Workspace access is open. I choose Done. Verify that Open Popover regains focus.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the trigger and its temporary form together in the public state transition.
2. Preserve this rule. Dismissing the form cannot submit its data.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

## Review scope

Use the [Kit measurements and source limits](../checks/04-acceptance/visuals.md).
Separate the Base showcase from the gallery. Check both focus paths and zero submissions on dismissal.
