# Chart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Chart gallery starts with Visitors. I scroll from Visitors to Traffic Sources. Confirm that a pie follows the stacked area display.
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
