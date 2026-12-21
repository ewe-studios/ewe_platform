# Chart plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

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
