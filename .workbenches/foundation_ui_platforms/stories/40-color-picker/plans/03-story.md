# Plan for ColorPicker · Gallery story

The previous plan records approval on 15 December 2026. This revision keeps product work on hold. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Run all fourteen [gallery cases](../checks/04-acceptance/gallery.feature) independently in Local and signed Server modes.
2. Compare headings, spacing, borders, icons, swatch fills and displayed values with the reference.
3. Check independent choices, hover, Escape, valid and invalid input and all four sizes.
4. Record each failed comparison and each unobservable detail separately.

## Implementation plan

1. Start the accent and first field at indigo-500. Leave the second field empty.
2. Subscribe only the Theme Color result to accent changes.
3. Apply one size choice to the three existing controls without replacing their values.
4. Keep Theme Color above Color Select. Center both 440-pixel groups.

[Kit image](../../../design/explorer-review/reference/light/17-colorpicker.jpg) · [Section measurements](../checks/04-acceptance/visuals.md)
