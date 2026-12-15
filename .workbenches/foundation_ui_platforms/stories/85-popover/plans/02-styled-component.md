# Popover — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A trigger sits near the window edge.
3. I open a popover near the window boundary. Verify that the body and dismissal control stay within reach.
4. Prepare the second case. The window has little space below the trigger.
5. I open the anchored panel. Verify that the bottom controls remain reachable without clipping.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the trigger and its temporary form. Keep the action rules in Base.
2. Preserve this rule. Dismissing the form cannot submit its data.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 52-popover](../../../design/explorer-review/reference/light/52-popover.jpg)
