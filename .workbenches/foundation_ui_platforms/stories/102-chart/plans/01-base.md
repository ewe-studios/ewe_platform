# Chart plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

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

- B1. Start with this condition. A report contains cash flow and product scores. The application changes one product score. Confirm that the summary reports the new score.
- B2. Start with this condition. A report contains signed cash flows. I read the report without a pointer. Confirm that the signed cash flow remains available in the summary.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. Each summary follows its own series.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The headless behavior owns the result without drawing it. The caller owns the source values.
Use `backends/foundation_ui/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare the returned values and the original input after each action.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Observe the result without a window or theme.

[Source index](../research/01-source.md)

## Independent input examples

Change only Alpha Performance from 88 to 94. Expect Beta Performance to remain 72.
Subtract expenses from revenue. Expect January 9,000, June −900 and August −600.
Keep these signs in the accessible summary. The gallery has no edit action.

## Read summaries before hover

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) includes both [base examples](../features/01-base.md#independent-input-examples).
Use the figures for context. Compare values from the caller with the named summary text.

| Case | Kit reference | Caller input | Observation |
|---|---|---|---|
| B1 | [Alpha vs Beta](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | [Six product scores per series](../checks/04-acceptance/values.md#product-scores) | Change only Alpha Performance from 88 to 94. Keep Beta at 72. |
| B2 | [Net Cash Flow](../../../design/explorer-review/reference/light/13-chart-page7.jpg) | [Revenue and expenses](../checks/04-acceptance/values.md#monthly-metrics) | Subtract expenses. Read January 9000, June −900 and August −600 before pointer input. |

1. Give each example its own caller data. Read both public chart summaries without a window or theme.
2. Record both summaries and the caller data before and after each read. Repeat the read.
3. Compare saved observations in the outcome steps. Check both series and the unchanged second chart.
4. Test the checks against a stale product score and lost deficit signs in an isolated copy.
5. Restore the public components and run both examples. Keep the gallery read-only.
