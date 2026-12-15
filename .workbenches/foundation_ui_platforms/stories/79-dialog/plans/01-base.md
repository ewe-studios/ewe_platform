# Dialog — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A form opens above my existing draft.
3. I cancel the form. Verify that the original draft remains and focus returns to the opener.
4. Prepare the second case. The form blocks Escape.
5. I press Escape with keyboard dismissal disabled. Verify that the form stays open and Cancel remains available.
6. Check the Base showcase. Edit profile is open. I choose Cancel. Verify that focus returns to Edit profile without saving.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the stack of forms and their opening controls together in the public state transition.
2. Preserve this rule. Only the top dialog can accept dismissal.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
