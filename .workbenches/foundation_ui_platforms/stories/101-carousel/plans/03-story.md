# Carousel plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Basic example starts on the first item. I press Right on the first item. Confirm that the centered numeral 2 appears with the second indicator selected.
- B5. Start with this condition. The second item is current. I choose Previous on the second item. Confirm that the first item returns.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Opposite moves restore the original item away from the bounds.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `CarouselStory` for this panel. Compare basic, custom, multiple-item and vertical controls. Test wrapping separately. Use Go to first and Go to last in Controlled.

[Kit visual references](../research/01-source.md#reference-images)

## Gallery comparison

Exercise all six groups independently. Check exact copy, geometry and selection before and after each action.
Keep the Controlled report synchronized with both arrow and command input.

[Visual checks and local images](../checks/04-acceptance/visuals.md) · [Gallery scenarios](../features/03-story.md#scenarios)

The owner approves implementation for all components after the Kit audit.

### Keep positions when the size changes

I move each group away from its starting position. I choose XSmall, Small, Large and Medium.
Each arrow and page button follows the [size table](../checks/04-acceptance/visuals.md#button-sizes-from-source).
The current pages, disabled directions and Controlled report stay unchanged.


### Verify Vertical input and clip

Use the [Kit procedure](../checks/04-acceptance/check.md#check-vertical-in-kit) for issue 2623.
Capture the arrow hit area and the focused viewport as separate observations.
Compare the [archived bounds](../checks/04-acceptance/visuals.md#vertical-archive-geometry) at the archive scale.

## Desktop audit for issue 2639

Keep the three-image preview separate. Render Basic, Custom controls, Multiple items, Vertical, Looping and Controlled in order.
Keep all six positions when Size changes. Use the application selection for Controlled.
Compare Basic at (271, 243) with width 854 and height 466. Check the centered 384-point card.
Run all 55 examples and the bounded navigation check in both desktop modes.

[Gallery comparison](../checks/04-acceptance/visuals.md) · [Input issue](https://github.com/ewe-studios/ewe_platform/issues/2349)

![Basic and custom controls](../../../design/explorer-review/reference/light/12-carousel.jpg)

![Vertical, Looping and Controlled](../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

![Vertical clipping in Kit](../../../design/explorer-review/reference/states/kit-carousel-vertical.png)
