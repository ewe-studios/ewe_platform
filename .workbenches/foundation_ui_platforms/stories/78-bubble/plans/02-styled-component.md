# Bubble — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The reaction sits at the logical end.
3. I switch to right-to-left text. Verify that the reaction moves to the left edge of the same reply.
4. Prepare the second case. The reaction has moved after a direction change.
5. I restore the original direction. Verify that the reaction returns to its original side without changing its count.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the reply and its reaction count. Keep the action rules in Base.
2. Preserve this rule. Only activation changes the reaction count.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 09-bubble-page2](../../../design/explorer-review/reference/light/09-bubble-page2.jpg) · [light 09-bubble](../../../design/explorer-review/reference/light/09-bubble.jpg)
