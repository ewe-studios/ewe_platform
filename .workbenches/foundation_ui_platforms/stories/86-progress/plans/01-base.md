# Progress — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. An upload reports progress as a percentage.
3. The upload reports 125 percent. Verify that the reported value stops at 100 percent.
4. Prepare the second case. The upload previously reported 60 percent.
5. The upload switches to an unknown duration. Verify that the task reports no numeric value.
6. Check the Base showcase. Uploading assets and Optimizing bundle report progress. I read both task values. Verify that their values are 68 and 32 percent respectively.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the upload and its reported value together in the public state transition.
2. Preserve this rule. A task without a known value exposes no percentage.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
