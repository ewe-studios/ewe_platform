# Alert — styled component plan

The owner approves the revised Alert plans. The [gallery plan](03-story.md) gives the desktop checks for issue 2731.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The overlap and payment notices are visible.
3. I compare a calendar alert with the payment error. Verify that the calendar icon accompanies the overlap title and the error keeps its own message.
4. Prepare the second case. The update notice has no close action.
5. I inspect its controls. Verify that no close button appears for that notice.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to visibility and size. Keep the action rules in Base.
2. Preserve this rule. Each close action affects only its own banner.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Revised checks

Compare [all measured sections](../checks/04-acceptance/visuals.md). Check the neutral calendar, rounded cards and square strips.
Verify both trailing Close buttons and reject extra controls. Compare all four padding settings.
