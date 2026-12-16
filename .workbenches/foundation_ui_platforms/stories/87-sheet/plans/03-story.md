# Sheet — gallery acceptance plan

The previous plan records approval on 15 December 2026. Product work stays paused for review of these changes.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Open Right Sheet... with the keyboard.
3. I choose Cancel. Verify that the opener regains focus after each close.
4. Prepare the second case. A sheet blocks backdrop dismissal.
5. I press the backdrop with overlay dismissal disabled. Verify that the sheet remains open.

Run the same example in Local and in-process Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

Use the [23 examples](../checks/04-acceptance/gallery.feature) and [visual checks](../checks/04-acceptance/visuals.md).
Add independent checks for the complete food order, pass-through presses and the Test Action tooltip.
Use the [closed light reference](../../../design/explorer-review/reference/light/64-sheet.jpg).
Compare the open states with source.

## implementation plan

1. Compose the Sheet example with named targets. Use the same actions on each supported host.
2. Preserve this rule. The sheet keeps the same opener across direction changes.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

Keep the placement form separate from the scrolling example.
Restore the previous focus after close. Keep the draft when OK or Escape closes the nested alert. Check each notice separately.
Give the Heart its own action. Stop that action before the food row handles it.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

Verify signed Server delivery separately. The simulated desktop does not verify signatures.
