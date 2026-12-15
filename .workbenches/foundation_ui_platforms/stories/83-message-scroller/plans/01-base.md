# MessageScroller — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I am reading message nine above the latest response.
3. Another part of the latest response arrives. Verify that message nine keeps its position and only one response grows.
4. Prepare the second case. I am reading message nine during a stream.
5. Another part arrives before I choose Latest. Verify that the view stays on message nine.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the conversation and its visible row together in the public state transition.
2. Preserve this rule. Only a request to follow can move a reader away from an earlier row.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
