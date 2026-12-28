# Plan for ColorPicker · Gallery story

The owner approves Kit implementation on 20 December 2026 after the component review. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Run all 23 [gallery cases](../features/03-story.md#scenarios) in Local and signed Server modes.
2. Compare headings, spacing, borders, icons, swatch fills and displayed values with the reference.
3. Check independent choices, hover, Escape, valid and invalid input and all four sizes.
4. Record each failed comparison and each unobservable detail separately.

## Implementation plan

1. Start the accent and first field at indigo-500. Leave the second field empty.
2. Subscribe only the Theme Color result to accent changes.
3. Apply one size choice to the three existing controls without replacing their values.
4. Keep Theme Color above Color Select. Center both 440-pixel groups.

[Kit image](../../../design/explorer-review/reference/light/17-colorpicker.jpg) · [Section measurements](../checks/04-acceptance/visuals.md)

## Desktop review for issue 2729

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers the [audited ColorPicker page](../../../checks/explorer-coverage/kit-audit.md).
The current example offers Blue and Red. The [Kit image](../../../design/explorer-review/reference/light/17-colorpicker.jpg) shows three independent controls.
Use the [gallery cases](../../40-color-picker/features/03-story.md#scenarios) and the [empty field example](../../41-color-select/features/03-story.md).
Compare [section measurements](../../40-color-picker/checks/04-acceptance/visuals.md) with the displayed page.

1. Open ColorPicker from the visible gallery. Check the selected row, size control and both sections.
2. Keep one selected color per control. Show a temporary preview until the user confirms a choice.
3. Open each form picker from its field or caret. Keep the other controls unchanged.
4. Follow the palette, manual entry, cancellation and size examples. Preserve each selection across size changes.
5. Use named rendering targets for each control. Keep the same behavior on local and signed server views.
6. Register each example in both desktop modes. Call only named Given, When and Then steps in each scenario.
7. Keep setup, input, frame control and measurements in the driver. Compare the observations in the named steps.
8. Record each outcome and image comparison. Keep missing evidence open.
