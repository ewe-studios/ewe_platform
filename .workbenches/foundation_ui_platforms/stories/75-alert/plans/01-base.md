# Alert — base behavior plan

The owner approves the revised Alert plans. The [gallery plan](03-story.md) gives the desktop checks for issue 2731.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A closable banner appears above a focused input.
3. I dismiss the banner. Verify that the banner closes once and the input keeps focus.
4. Prepare the second case. The banner has already closed.
5. I try to close the absent banner again. Verify that the close count stays at one.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep banner visibility and dismissal count together in the public state transition.
2. Preserve this rule. Each close action affects only its own banner.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

## Revised checks

Keep the focused input and count in the base fixture. Check a second close request against the absent banner.
Verify that maintenance can notify its listener without changing visibility.
