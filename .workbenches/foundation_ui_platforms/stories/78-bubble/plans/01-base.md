# Bubble — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A reply has an unselected reaction at its end.
3. I activate the reaction. Verify that one reaction action occurs and the reply stays unselected.
4. Prepare the second case. The reaction starts unselected.
5. I move focus to the reaction without activating it. Verify that the selection and count stay unchanged.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the reply and its reaction count together in the public state transition.
2. Preserve this rule. Only activation changes the reaction count.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
