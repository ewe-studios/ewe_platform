# LineChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Original Kit layout

Use [the four line cards](../../../design/explorer-review/reference/light/13-chart-page12.jpg) below the wide Orders example.
Match [cards 25 through 28](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Use the monthly recurring revenue series for the first line. The monthly revenue bars use a different series.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The line examples show monthly data. I open Deploys. Confirm that a dot identifies each monthly observation.
- B5. Start with this condition. The line group is open. I open Active Subscriptions. Confirm that the line changes in steps.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Each trend card shows its specified connection or point style.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate LineChart registration. Compare Monthly Recurring Revenue, straight conversion segments, stepped subscriptions and deployment dots.

[Kit visual references](../research/01-source.md#reference-images)
