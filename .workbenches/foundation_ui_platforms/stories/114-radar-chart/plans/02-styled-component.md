# Proposed RadarChart plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. Alpha scores 3 and Beta scores 5 on one spoke. I compare both profiles on that spoke. Confirm that the Beta point lies farther from the center.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. Greater scores lie farther out on a common scale.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The themed component owns visible layout and color. The base behavior owns the result.
Use `backends/foundation_ui/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare visible content, geometry and accessible names at both widths.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Compare light and dark themes with the same content.

[1320x1000-dark Chart-radar-multiple](../../../design/explorer-review/reference-followup/1320x1000-dark/components/Chart-radar-multiple.png) · [640x760-light Chart-radar-multiple](../../../design/explorer-review/reference-followup/640x760-light/components/Chart-radar-multiple.png)
