# Progress — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Both indicators represent one upload.
3. I inspect both indicators at 60 percent. Verify that both fills and both accessible values indicate 60 percent.
4. Prepare the second case. The upload has no numeric estimate.
5. I inspect both shapes. Verify that neither shape announces zero percent.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the upload and its reported value. Keep the action rules in Base.
2. Preserve this rule. A task without a known value exposes no percentage.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 53-progress](../../../design/explorer-review/reference/light/53-progress.jpg)
