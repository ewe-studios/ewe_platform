# Sheet — base behavior plan

The previous plan records approval on 15 December 2026. Product work stays paused for review of these changes.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. An end sheet opens from a settings button.
3. I press Escape inside the sheet. Verify that the sheet closes once and the settings button regains focus.
4. Prepare the second case. A sheet blocks backdrop dismissal.
5. I press the backdrop with overlay dismissal disabled. Verify that the sheet remains open.
6. Check the Base showcase. I open Settings from Open settings. I choose Done. Verify that the panel closes once and focus returns to Open settings.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the open panel and its logical edge together in the public state transition.
2. Preserve this rule. The sheet keeps the same opener across direction changes.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

Check that Escape and permitted outside presses request closure before notification.
Reject both events for a blocked backdrop or title bar press.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
