# Empty — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. No projects found appears for my query.
3. I choose Clear search after a search with no matches. Verify that the query clears and the example returns to its reset state.
4. Prepare the second case. The search has no results.
5. I try Next with no matching rows. Verify that no previous project opens.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Empty example with named targets. Use the same actions on each supported host.
2. Preserve this rule. An empty result cannot retain a selected project.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 29-empty](../../../design/explorer-review/reference/light/29-empty.jpg)
