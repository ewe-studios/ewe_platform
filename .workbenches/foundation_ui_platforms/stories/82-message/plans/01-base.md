# Message — base behavior plan

Product implementation remains on hold. These corrections do not grant approval.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. One conversation contains two messages and an unsent draft.
3. I retry a failed file on the second message. Verify that only that file receives one retry request.
4. Prepare the second case. Focus is on the retry command.
5. I move past Retry without activating it. Verify that no retry starts and both messages remain.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the message and its attached file together in the public state transition.
2. Preserve this rule. A retry cannot change an unrelated draft.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit layout and comparison limits](../checks/04-acceptance/visuals.md)

Use separate Foundation data for this feature. The gallery has no failed file or draft.
