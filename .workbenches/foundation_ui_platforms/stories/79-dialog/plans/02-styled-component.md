# Dialog — styled component plan

The previous plan records approval on 15 December 2026. This revision awaits owner approval. Product work remains paused.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The form has more content than fits.
3. I scroll to the bottom of the dialog. Verify that the final content and the Cancel and Confirm buttons are reachable.
4. Prepare the second case. The dialog has no title.
5. I open Dialog without Title. Verify that the body appears without a blank heading.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to the stack of forms and their opening controls. Keep the action rules in Base.
2. Preserve this rule. Only the top dialog can accept dismissal.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Dialog evidence

Compare all nine launchers, the focus card and the open Basic Dialog in the [visual guide](../checks/04-acceptance/visuals.md).
Check the 400 pixel footer, warning icon, table widths and fixed scrolling surface before accepting the layout.
