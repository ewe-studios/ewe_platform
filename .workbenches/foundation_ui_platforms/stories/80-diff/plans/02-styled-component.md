# Diff — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The second change is current in Unified.
3. I switch from Unified to Split. Verify that the marked lines still identify the second change in the same file.
4. Prepare the second case. The file contains no changes.
5. I switch from Split to Unified. Verify that no change marker appears in the gutter.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the file and its current changed range. Keep the action rules in Base.
2. Preserve this rule. The current range belongs to the displayed file.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 24-diff](../../../design/explorer-review/reference/light/24-diff.jpg)
