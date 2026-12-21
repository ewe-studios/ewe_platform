# Skeleton — base behavior plan

Product implementation remains paused. This revision awaits review.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Keep profile arrival in this fixture separate from the passive gallery.

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A profile card waits for content.
3. The profile arrives. Verify that the profile replaces all loading shapes in reading order.
4. Prepare the second case. Profile data has yet to arrive.
5. I press Tab while only loading shapes exist. Verify that focus skips every loading shape.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the loading state and its replacement content together in the public state transition.
2. Preserve this rule. A loading shape never receives focus.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
