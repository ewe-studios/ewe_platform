# TouchSelection — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Both handles bound a two-word selection.
3. I scroll the leading end outside the visible area. Verify that only the trailing handle remains visible and the selected range stays intact.
4. Prepare the second case. One end lies outside the visible area.
5. I inspect the edge of the field. Verify that no extra handle appears at that edge.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the selected range and its visible handles. Keep the action rules in Base.
2. Preserve this rule. Scrolling never changes the selected text.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 36-input-visual-only-page2](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg) · [light 36-input-visual-only-page3](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg) · [light 36-input-visual-only](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)
