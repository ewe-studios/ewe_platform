# Proposed AreaChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The stacked visitor example is available. I open Visitors. Confirm that Desktop and Mobile share the April to June 2025 timeline.
- B5. Start with this condition. The time series gallery is open. I inspect Intraday Price. Confirm that the chart leaves room for the rest of the day.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Time labels delimit the reported interval.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate AreaChart registration. Compare Visitors, Active Users, Sessions, Revenue vs Last Year and Intraday Price. Check both years in the gradient example.

[1320x1000-dark Chart-area-stacked](../../../design/explorer-review/reference-followup/1320x1000-dark/components/Chart-area-stacked.png) · [640x760-light Chart-area-stacked](../../../design/explorer-review/reference-followup/640x760-light/components/Chart-area-stacked.png)
