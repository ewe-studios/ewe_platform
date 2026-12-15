# History — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I have returned to A after visiting B.
3. I open C. Verify that C becomes current and Forward becomes unavailable.
4. Prepare the second case. I undo two grouped changes.
5. I make a new edit after undo. Verify that Redo cannot restore the abandoned changes.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the current entry and its remaining history together in the public state transition.
2. Preserve this rule. A new branch excludes all abandoned forward entries.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
