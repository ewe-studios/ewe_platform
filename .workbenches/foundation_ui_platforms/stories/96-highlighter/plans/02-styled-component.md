# Highlighter — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A Rust line contains a variable declaration.
3. I compare the keyword with a neighboring variable. Verify that the keyword has its own style and the variable keeps its spelling.
4. Prepare the second case. Language support is off.
5. I display the source as plain text. Verify that no old keyword color remains.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the source text and its marked ranges. Keep the action rules in Base.
2. Preserve this rule. Styling cannot change the underlying source.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 28-editor](../../../design/explorer-review/reference/light/28-editor.jpg)
