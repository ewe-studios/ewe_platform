# Icon plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. This comparison update leaves product implementation on hold.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. The search shape appears in two colors. I compare the search symbol with its colored copy. Confirm that the same shape appears in two colors.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. Color changes preserve the search shape.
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

Use the [light Kit image](../../../design/explorer-review/reference/light/34-icon.jpg) and [measurements](../checks/04-acceptance/visuals.md).
Compare the 14 and 24 pixel lenses at the default size. Keep the same lens and handle proportions.
Check the primary color role separately. Use distinct foreground and primary values for the styled fixture.
The light gallery resolves both group foreground and primary to #171717. It cannot prove the contrasting color case.
The dark theme has no matching capture.
