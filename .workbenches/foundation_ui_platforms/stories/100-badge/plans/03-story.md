# Badge plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Badge panel shows unread messages. I open the Dot example. Confirm that the dot contains no number.
- B5. Start with this condition. The Badge panel is open. I compare the Color examples. Confirm that I see a blue count of 3 and a green dot.

## Gallery comparison

1. Compare all six groups against the [measured reference](../checks/04-acceptance/visuals.md).
2. Open Size and check the four choices and selection.
3. Check the fixed and adjustable portraits at every size.
4. Reject missing groups, shifted markers, substitute pictures and extra controls.
5. Run the Inbox and Document pin cases separately in the application preview.
6. Inspect each real window before recording visual acceptance.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. A dot carries no numeric label.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `BadgeStory` for this panel. Compare icons and portraits with counts 3 and 103. Inspect the nested check, star, asterisk and sun.

[Kit visual references](../research/01-source.md#reference-images)

## Desktop audit for issue 2600

The [gallery feature](../features/03-story.md) separates six fixed examples from the editable Inbox.
The published panel shows four inline choices. Kit shows one Size menu with Medium selected.
Use the [measured examples](../checks/04-acceptance/visuals.md). Kit supplies one light image at Medium.

![Kit Badge examples](../../../design/explorer-review/reference/light/07-badge.jpg)

1. Keep Inbox, Clear and the Document pin in the editable example.
2. Check the five portraits and the four sizes in local and signed server modes.
3. Center the six frames at column 698. Measure rows 220, 338, 488, 638, 788 and 938.
4. Check all 17 indicator backgrounds per size. Verify the marker glyphs and one-pixel borders separately.
5. Keep the second and fourth Nested portraits at 80 and 24 pixels. Check their markers after each size change.
6. Compare Bell and Inbox at 12, 14, 16 and 24 pixels. Keep the dots at six pixels.
7. Capture the menu, the six examples and narrow views. Check the remaining sizes against Kit source.
