# Popup — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The popup uses a leading corner.
3. I reverse the reading direction away from the boundary. Verify that the leading corner moves from left to right.
4. Prepare the second case. The window has no space below the anchor.
5. I request placement below it. Verify that the panel adjusts without hiding its commands.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the anchor and the available window area. Keep the action rules in Base.
2. Preserve this rule. The adjusted position preserves access to the commands.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 52-popover](../../../design/explorer-review/reference/light/52-popover.jpg)
