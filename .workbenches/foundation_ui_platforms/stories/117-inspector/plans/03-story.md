# Inspector plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Desktop window reference

Use the [observed Inspector layout and edit sequence](../features/03-story.md#inspect-the-size-label).
Keep invalid text in the lower editor separate from unknown methods in Rust Styles.
The [ColorPicker image](../../../design/explorer-review/reference/light/17-colorpicker.jpg) identifies the source control before Inspector opens.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The desktop inspector is open. I switch selection between two named elements. Confirm that the inspector shows the second element and its style.
- B5. Start with this condition. The second element is selected. I submit invalid JavaScript Object Notation (JSON) text. Confirm that the diagnostic appears without changing either element.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Open the desktop inspector over two named Explorer controls. Apply valid changes only to the selection.
3. Enforce this rule. Selection determines which style the inspector displays.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The desktop window supplies the named elements. The inspector owns the selection and edit diagnostics.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare the selected element with the inspector entry.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Inspector is a desktop window tool. It has no separate Kit gallery registration. Use the desktop inspector on two named controls. Compare a valid edit with invalid JavaScript Object Notation (JSON) text on the second control.

[Kit visual references](../research/01-source.md#reference-images)
