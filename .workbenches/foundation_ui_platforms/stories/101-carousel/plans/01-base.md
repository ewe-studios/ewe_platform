# Carousel plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B1. Start with this condition. The first of three items is active. I choose Next. Confirm that the second item becomes active.
- B2. Start with this condition. The bounded collection shows item three of three. I try Next at the last item without looping. Confirm that the last item stays active.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. A bounded Previous or Next action moves at most one position.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The headless behavior owns the result without drawing it. The caller owns the source values.
Use `backends/foundation_ui/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare the returned values and the original input after each action.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Observe the result without a window or theme.

[Source index](../research/01-source.md)

## Gallery comparison

Stop at the last full window. Multiple items stops at 3–5. Vertical stops at 2–3. Only Looping wraps.
Ignore keys on the other axis. Home, End and page choices can skip positions.

[Visual checks and local images](../checks/04-acceptance/visuals.md) · [Gallery scenarios](../features/03-story.md#scenarios)

The owner approves implementation for all components after the Kit audit.

## Desktop audit for issue 2639

Check Previous and Next at each end. Only Looping wraps.
Use the number of visible cards to determine the last starting position.
Keep the selected position in Controlled when the application changes the size.

[Gallery comparison](../checks/04-acceptance/visuals.md) · [Input issue](https://github.com/ewe-studios/ewe_platform/issues/2349)

![Basic and custom controls](../../../design/explorer-review/reference/light/12-carousel.jpg)

![Vertical, Looping and Controlled](../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

![Vertical clipping in Kit](../../../design/explorer-review/reference/states/kit-carousel-vertical.png)
