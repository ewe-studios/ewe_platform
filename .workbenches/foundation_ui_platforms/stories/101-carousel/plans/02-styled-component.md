# Carousel plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. Looping is off. I reach the last item in a bounded row. Confirm that the Next control looks disabled and cannot advance.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. Navigation availability follows the current position.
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

## Gallery comparison

Check square slides, the three equal columns and the two rectangular rows. Center each numeral.
Compare disabled controls, custom labels, selected pages and arrow directions with the reference.

[Visual checks and local images](../checks/04-acceptance/visuals.md) · [Gallery scenarios](../features/03-story.md#scenarios)

The owner approves implementation for all components after the Kit audit.

## Desktop audit for issue 2639

Check focus and disabled controls separately. Test direction keys, Home and End on the focused group.
Check axis selection and release for mouse and wheel input. Verify reduced motion separately.
Keep the Vertical control hit areas outside the clipped surface at the reference size.

[Gallery comparison](../checks/04-acceptance/visuals.md) · [Input issue](https://github.com/ewe-studios/ewe_platform/issues/2349)

![Basic and custom controls](../../../design/explorer-review/reference/light/12-carousel.jpg)

![Vertical, Looping and Controlled](../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

![Vertical clipping in Kit](../../../design/explorer-review/reference/states/kit-carousel-vertical.png)
