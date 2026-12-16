# Tag plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. This revision awaits review. Product implementation remains paused.

Check both Danger borders. Compare transparent and solid backgrounds, text color and matching bounds.

[Tag measurements and visual checks](../checks/04-acceptance/visuals.md)

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. Both Danger styles are present. I compare the filled and outlined Danger tags. Confirm that both show Danger and only the outlined example uses an outline style.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. The outline changes the edge without replacing the label.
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
