# Plan for Editor · Themed component

The previous plan records approval on 15 December 2026. This revision awaits review. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that a focused editor contains three lines.
2. I apply a larger font size.
3. Verify that the text grows and the three lines retain their characters.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the themed component to the outcome in the feature.
3. Run the case and record the observed result.

[Kit visual references](../research/01-source.md#reference-images)

Compare size 11 with size 20. Keep all three lines and the selection.
Use the [light Code view](../../../design/explorer-review/reference/light/28-editor.jpg) for alignment and syntax colors.
Use the [visual check](../checks/02-visual-reference/check.md) for gutter marks and range styles.
