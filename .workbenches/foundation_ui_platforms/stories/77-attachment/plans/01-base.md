# Attachment — base behavior plan

The prior plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

Use the application draft fixture only. Kit callbacks leave the samples unchanged.

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Photo.png has a network error in my draft.
3. I retry the file. Verify that one attempt starts for the existing file.
4. Prepare the second case. I remove the file during retry.
5. The removed file reports success late. Verify that the file stays absent and no success announcement occurs.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the draft file and its current upload attempt together in the public state transition.
2. Preserve this rule. A late result cannot restore a removed file.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
