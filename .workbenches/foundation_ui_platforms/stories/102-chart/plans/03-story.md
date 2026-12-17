# Chart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Chart reference and scope

Use the [38 cards and their original images](../features/03-story.md#read-all-38-chart-cards-in-order).
Keep the [data tables](../checks/04-acceptance/values.md) in source order.
Use the [pointer examples](../features/03-story.md#read-values-with-the-pointer) for guides, amounts and dismissal.

1. Keep all eight groups in order. Start each group on a new row.
2. Match each card by group, position and variant. Several cards share a title.
3. Preserve the [first row](../../../design/explorer-review/reference/light/13-chart.jpg) and [last row](../../../design/explorer-review/reference/light/13-chart-page17.jpg).
4. Apply the same layout rules to all intermediate rows.
5. Keep Replay above the scrolling cards. Replay animated charts at the current position. Keep the device stacks fully visible.
6. Preserve values when the number of columns changes.
7. Draw Desktop and Mobile from one baseline in [Visitors](../../../design/explorer-review/reference/light/13-chart.jpg). Add the two counts only for the footer.
8. Stack Desktop, Mobile, Tablet and Watch in [Visitors by Device](../../../design/explorer-review/reference/light/13-chart-page4.jpg).

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Chart gallery starts with Visitors. I scroll from Visitors to Traffic Sources. Confirm that a pie follows the Visitors area display.
- B5. Start with this condition. The candle cards are visible. I scroll past the candle examples. Confirm that the income statement flows follow the four candle cards.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Scrolling preserves the order of chart groups.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `ChartStory` for this panel. Compare the eight groups in source order. Read 38 cards. Replay repeats the animation with the same data. The gallery has no score editor.

[Kit visual references](../research/01-source.md#reference-images)

## Gallery contract

[Visual checks for every group](../checks/04-acceptance/visuals.md) · [Values](../checks/04-acceptance/values.md) · [Gallery scenarios](../checks/04-acceptance/gallery.feature)

Check 24 scenarios and the four rows of the resize outline in both delivery modes.
Reject extra controls, missing periods, incorrect data, clipped cards and an incomplete final row.
The final row of bars at two columns contains one full-width Orders card.
