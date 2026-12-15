# Dialog — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The form has more content than fits.
3. I scroll to the bottom of the dialog. Verify that the final content and the Cancel and Confirm buttons are reachable.
4. Prepare the second case. The dialog has no title.
5. I open Dialog without Title. Verify that the body appears without a blank heading.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the stack of forms and their opening controls. Keep the action rules in Base.
2. Preserve this rule. Only the top dialog can accept dismissal.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[dark 23-dialog-open](../../../design/explorer-review/reference/dark/23-dialog-open.jpg) · [dark 23-dialog](../../../design/explorer-review/reference/dark/23-dialog.jpg) · [light 23-dialog-page2](../../../design/explorer-review/reference/light/23-dialog-page2.jpg) · [light 23-dialog](../../../design/explorer-review/reference/light/23-dialog.jpg)
