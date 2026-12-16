# Separator visual checks

Use the original [light Kit image](../../../../design/explorer-review/reference/light/61-separator.jpg) at 1141 × 1399 pixels.
Measure right and down from the upper left. Coordinates below approximate visible ink or border edges in image pixels.
Use the same scale for comparison. Compare offsets from the detail area when the surrounding window differs.

## Source dimensions

[Story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs) sets each inner section width to 520 logical pixels.
[Section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) centers the children and hides horizontal overflow.
The section stack uses gap 6. Each outlined group has bottom margin 6.
The medium title and extra-small muted description use gap 1.
These numbers name Kit spacing steps.
[Separator](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/separator.rs) uses the theme border color and a one-pixel stroke.
Each dash covers four logical pixels and leaves two clear.
The extra-small muted labels use background fill and padding steps 2 horizontally and 1 vertically.

## Light stroke measurements

Coordinates include both endpoints. The following samples use the original image.
Each number applies to red, green and blue on a scale from 0 to 255.

| Rule | Stroke position | Value | Background position | Value |
| --- | --- | --- | --- | --- |
| Horizontal solid | (500,235) | 226 | (500,241) | 255 |
| Horizontal dashed | (480,294) | 224 | (484,294) | 255 |
| Vertical solid | (621,485) | 225 | (625,485) | 255 |
| Vertical dashed | (698,471) | 227 | (698,475) | 255 |
| In Context solid | (500,773) | 223 | (500,780) | 255 |

The outline at (500,203) measures 226. The source uses the theme border color for all rules.
Image compression changes individual samples. The following limits are test tolerances, not source values.
Require a background of at least 250 per channel. Each visible stroke channel must be 22 to 38 levels darker.
Allow at most four levels between the highest and lowest visible stroke channels.
Reject black, tinted, transparent and nearly white replacements.

## Image anchors

The detail area starts at x 255. The bold black Separator title starts near (271,61).
The gray line at (271,100) reads “A separator that can be either vertical or horizontal.”
A thin divider sits at y 135. All three groups leave about 16 pixels on either side.
Each has a white fill, thin pale gray rounded outline and left-aligned gray heading above a smaller gray description.
All examples are static. Reject icons, buttons, selection feedback, clipped text, extra sections or horizontal scrolling in any group.

### [Horizontal](../../../../design/explorer-review/reference/light/61-separator.jpg)

First heading at (271,156). Description at (271,179) reads “Separates stacked content, with optional labels and dashed rules.”
Outline spans (271,203) to (1124,354). Four pale rules run from x 438 through 957.
Read down at y 235, 265, 294 and 324. Expect solid, solid with “With Label”, dashed, dashed with “Dashed With Label”.
Keep both gray labels centered at x 698. Leave about eight pixels clear on both sides of each label.
The stack uses gap 4 and top margin 4 in source.
Reject shorter lines, uneven spacing, displaced labels, strokes through text, missing rules or a fifth rule.

### [Vertical](../../../../design/explorer-review/reference/light/61-separator.jpg)

Second heading at (271,407). Description at (271,430) reads “Separates actions or values arranged in a row.”
Outline spans (271,454) to (1124,587). Center the row with about 16 pixels above and below.
Four pale rules run from y 471 through 570 at x 621, 660, 698 and 744.
Read rightward. Expect solid, solid with “Solid”, dashed, dashed with “Dashed”.
Both small gray labels read horizontally at y 521. The source sets height 100 and gap 4 between item boxes.
Reject rotated text, overlapping strokes, unequal heights, missing or extra columns and a row aligned to either edge.

### [In Context](../../../../design/explorer-review/reference/light/61-separator.jpg)

Third heading at (271,640). Description at (271,663) reads “Horizontal and vertical rules can structure compact content.”
Outline spans (271,687) to (1124,832). The centered block leaves about 53 pixels on each side.
“Hello GPUI Component” starts near (324,711) in dark body text.
The smaller gray sentence at (324,743) occupies one line.

> GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI.

A pale solid line spans x 324 through 1071 at y 773. Its measured width exceeds the source section width.
Do not constrain this sentence or line to 520 image pixels.
Dark body text reads “Docs”, “GitHub”, “Source” at x 324, 394, 477 near y 797.
The source uses gap 2 inside the text pair and gap 4 between groups and row items.
It inserts two vertical dashed rules between the three values. The image does not resolve their strokes.
Check their type and placement separately. Do not infer their height from the image.
Reject wrapping at this size, centered row text, missing or extra values, action results or a reset control.
