# Proposed LineChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The line examples show monthly data. I open Deploys. Confirm that a dot identifies each monthly observation.
- B5. Start with this condition. The line group is open. I open Active Subscriptions. Confirm that the line changes in steps.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Each trend card shows its specified connection or point style.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate LineChart registration. Compare monthly revenue, straight conversion segments, stepped subscriptions and deployment dots.

[1320x1000-dark Chart-line-dots](../../../design/explorer-review/reference-followup/1320x1000-dark/components/Chart-line-dots.png) · [640x760-light Chart-line-dots](../../../design/explorer-review/reference-followup/640x760-light/components/Chart-line-dots.png)
