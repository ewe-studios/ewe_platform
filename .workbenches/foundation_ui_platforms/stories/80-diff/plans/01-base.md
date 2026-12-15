# Diff — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A file has two changed ranges and the first is current.
3. I choose Next change. Verify that the second range becomes current.
4. Prepare the second case. The first file has changes.
5. I load an unchanged file. Verify that Previous change and Next change are both disabled.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the file and its current changed range together in the public state transition.
2. Preserve this rule. The current range belongs to the displayed file.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
