# Shimmer — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The animated label wraps across two lines.
3. I enable reduced motion on a wrapping label. Verify that the highlight stops and the text keeps its line breaks.
4. Prepare the second case. The label spans two lines.
5. I disable animation. Verify that the text does not collapse onto a single line.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the label and its replay count. Keep the action rules in Base.
2. Preserve this rule. Animation never replaces the label text.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 65-shimmer](../../../design/explorer-review/reference/light/65-shimmer.jpg)
