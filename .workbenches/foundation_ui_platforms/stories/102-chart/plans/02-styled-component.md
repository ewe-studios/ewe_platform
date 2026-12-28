# Chart plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

## Reference review on 21 December 2026

The owner approves component work after each Kit audit. [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) tracks the Chart differences.
The review checks 18 reference images, 570 table rows and both annual reports.
The current desktop has all 38 positions. Its sample data and missing Replay control prevent a match.

[![Visitors and circular charts in Kit](../../../design/explorer-review/reference/light/13-chart.jpg)](../checks/04-acceptance/visuals.md)

Keep the editable preview separate from the read-only gallery.
Each scenario calls only named Given, When and Then steps.
The domain-specific language (DSL) owns expected results. The driver owns setup, visible input and observations.
Show a failing example before correcting the implementation.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. The cash flow includes both signs. I compare the surplus and deficit bars. Confirm that the bars extend on opposite sides of zero.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. The sign determines the side of zero.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The themed component owns visible layout and color. The base behavior owns the result.
Use `backends/foundation_ui/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare visible content, geometry and accessible names at both widths.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Compare light and dark themes with the same content.

[Kit visual references](../research/01-source.md#reference-images)

## Sign and placement

Compare [Net Cash Flow](../checks/04-acceptance/visuals.md#4-bars) at panel widths 607 and 608.
January rises 9,000 above zero. June falls 900 below zero. August falls 600 below zero.
Reject a second baseline or a change of sign after resizing.

## Compare Net Cash Flow through a resize

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) includes [B3](../features/02-styled-component.md#sign-and-placement).
Use the [monthly values](../checks/04-acceptance/values.md#monthly-metrics) for amounts and [page 7](../../../design/explorer-review/reference/light/13-chart-page7.jpg) for context.

[![The signed bars on page 7](../../../design/explorer-review/reference/light/13-chart-page7.jpg)](../checks/04-acceptance/visuals.md#4-bars)

1. Open Chart from the gallery. Compare the same Net Cash Flow card in both desktop modes.
2. Measure the detail pane at 607 and 608 pixels. Reveal the plot and read its title, summary and bars.
3. Repeat the observations. Toggle the theme through the visible control. Measure both widths again.
4. Check all twelve starts against one zero line. January rises 9000, June falls 900 and August falls 600.
5. Compare the signed values with the summary and chart readings. Check that the same scale applies to each bar.
6. Displace a deficit from zero in an isolated test copy. Verify rejection, restore the component and repeat the checks.

The driver measures the rendered pane and bars. The outcome steps compare only saved observations.
Keep the editable visits preview and its tests separate.
