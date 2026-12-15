# Proposed CandlestickChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The candle cards share 40 sessions. I compare Daily and Every tenth label. Confirm that the second card shows fewer dates for the same 40 sessions.
- B5. Start with this condition. The final daily session has a closing price. I inspect the closing summary. Confirm that the closing value matches the last session.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Date spacing leaves the session count unchanged.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate CandlestickChart registration. Compare body ratios 0.5, 0.8 and 1.0. Compare label intervals of five and ten sessions.

[640x760-dark Chart-candles-wide](../../../design/explorer-review/reference-followup/640x760-dark/components/Chart-candles-wide.png) · [640x760-light Chart-candles-wide](../../../design/explorer-review/reference-followup/640x760-light/components/Chart-candles-wide.png)
