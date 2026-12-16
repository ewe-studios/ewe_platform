# Welcome plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. The introduction fills more than one screen. I select a paragraph and scroll. Confirm that the text remains selectable in the formatted document.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. Scrolling preserves selectable text.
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

## Revision for review

The earlier approval applies to the previous plan. Product changes remain paused.
Measure the centered logo, article margins, badge row and both table grids. Compare the selected substring before and after scrolling.
Use the [original Kit captures and section measurements](../checks/04-acceptance/visuals.md).
Follow the [gallery cases](../checks/04-acceptance/gallery.feature) and record failures separately for each delivery mode.
