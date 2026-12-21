# ThemeColors plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. These revisions await review. Product work stays paused.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. The active window uses a light theme. I compare the dark preview with the window. Confirm that the samples use dark colors while the surrounding window stays light.

## Kit comparison

Check the [measured layout and sample values](../checks/04-acceptance/visuals.md).
Preview Default Dark inside a light window. Global Background changes from `#ffffff` to `#0a0a0a`.
Keep window controls light until Set Theme. Use the preview mode for the checkerboard and label contrast.
Check both inherited dots, the active Check and the temporary copy Check separately.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. Preview colors stay within the sample until application.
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
