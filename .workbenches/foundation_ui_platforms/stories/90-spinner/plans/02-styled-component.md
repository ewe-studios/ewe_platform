# Spinner — proposed styled component plan

This proposal needs owner approval before implementation.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The task is already busy.
3. I replace the default spinning icon with LoaderCircle. Verify that the circular icon rotates and the same task name remains.
4. Prepare the second case. A task is already busy.
5. I change the rotation speed. Verify that the status name stays unchanged.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Bind the themed parts to the active task and its loading status. Keep the action rules in Base.
2. Preserve this rule. A change of icon cannot start another task.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 70-spinner](../../../design/explorer-review/reference/light/70-spinner.jpg)
