# Tooltip — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The Info control has a shortcut.
3. I focus Info. Verify that the hint stays separate from the Info control name.
4. Prepare the second case. The Search button has no shortcut binding.
5. I show its hint. Verify that the hint contains no shortcut from Info.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the trigger and its pending hint. Keep the action rules in Base.
2. Preserve this rule. A hint requires a live trigger.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 82-tooltip](../../../design/explorer-review/reference/light/82-tooltip.jpg)
