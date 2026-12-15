# Sheet — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The sheet uses the logical end edge.
3. I switch the end placement from left-to-right to right-to-left text. Verify that the panel moves from the right edge to the left edge.
4. Prepare the second case. The settings sheet is closed.
5. I reverse the reading direction. Verify that no sheet or backdrop appears.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the open panel and its logical edge. Keep the action rules in Base.
2. Preserve this rule. The sheet keeps the same opener across direction changes.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 64-sheet](../../../design/explorer-review/reference/light/64-sheet.jpg)
