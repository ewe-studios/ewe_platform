# NumberInput visual checks

## Light capture

Use the [local Kit image](../../../../design/explorer-review/reference/light/49-numberinput.jpg) at 1141 × 1399 pixels.
The origin is the top left. Coordinates below are approximate screenshot pixels. Right and bottom edges exclude the next pixel.
Compare the content column independently of the host window controls. Keep one scale for all six rows.

The sidebar ends at x 255. The white content column has 16 pixels of horizontal padding.
The bold black NumberInput heading starts near (271, 61). The muted line starts near (271, 100).
It reads “Adjust constrained numeric values precisely with typing or increment and decrement controls.”
A fine rule crosses the column at y 135. The first heading starts about 20 pixels below it.

## Source dimensions

[Story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L206-L269)
sets a vertical stack with `gap_3`, section width `w_128` and requested field width 260 logical pixels.
[Section](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs)
uses an outlined group with `mb_6`, centered wrapping content and hidden horizontal overflow.
The medium weight heading sits above a muted extra-small description with `gap_1`.
[Field](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/number_input.rs#L165-L253)
uses a flexible frame. The standard and small heights use `h_8` and `h_6`.
Step buttons fill the interior height. Their minimum widths use `min_w_8` and `min_w_6` respectively.
The focus border follows the whole standard frame. Disabled opacity is 0.5.
Compare the rendered width with the image. The requested width alone does not describe the result.

## Measurements common to every section

Use the following rules for each linked row. Heading and description start at x 271.
Their visible tops differ by about 23 pixels. Each description ends about 14 pixels above its box.
Use medium gray headings, smaller gray descriptions and single-line centered numbers.
Each white rounded box spans x 271–1125 with a thin pale gray outline.
Center one field at x 698 with edges at x 442 and 954. This uses about 60 percent of the box width.
Leave 171 pixels on each side and 17 above and below. Leave about 39 pixels before the next heading.
Standard fields have a white fill, thin light gray rounded border and dark text.
Place a horizontal Minus at x 459 and a Plus at x 937. Center both on the number vertically.
Use small line icons without separate outlines. Keep all text, icons and borders inside the box.
Each row below gives heading top, description top, box interval, field interval and center in that order.

| Order and Kit image | Description | Vertical measurements | Content and exceptions |
| --- | --- | --- | --- |
| 1 [Default](../../../../design/explorer-review/reference/light/49-numberinput.jpg) | Application-managed step events. | 156, 179, 203–269, 220–252, 236 | Black 1. Both buttons active. |
| 2 [Disabled](../../../../design/explorer-review/reference/light/49-numberinput.jpg) | Read-only disabled state. | 309, 332, 356–422, 373–405, 389 | Pale gray fill. Fade the border, 100 and both buttons. Reject edits and steps. |
| 3 [Suffix](../../../../design/explorer-review/reference/light/49-numberinput.jpg) | Small size with a suffix action. | 462, 485, 509–567, 526–550, 538 | Faded Minus at x 455. Muted Unsized Integer near x 692. Extra-small circled Info at x 915 before active Plus at x 941. No help. |
| 4 [Range](../../../../design/explorer-review/reference/light/49-numberinput.jpg) | Step buttons disable at the minimum and maximum. | 607, 630, 654–720, 671–703, 687 | Black 10. Fade only Plus. At zero fade only Minus. At nine enable both. |
| 5 [Number format](../../../../design/explorer-review/reference/light/49-numberinput.jpg) | Grouping, decimals, range, and step. | 760, 783, 807–873, 824–856, 840 | The capture reads 1234.56. Both buttons active. Check grouped output separately after a step. |
| 6 [Custom style](../../../../design/explorer-review/reference/light/49-numberinput.jpg) | Appearance-free input with dynamic steps. | 913, 936, 960–1026, 977–1009, 993 | Dark 0.9 and both active buttons over rounded gray fill. Omit the standard field outline. Source requests secondary background and info text. |

## Rejection and evidence

Reject missing, duplicated, reordered or additional rows, including a seventh Quantity field.
Reject text buttons, reversed icons, Info after Plus, wrong emphasis, clipped numbers and overlapping targets.
Reject a narrow 260-pixel rendering at capture scale, a full-width field, equal heights for all rows or unequal horizontal margins.
Reject a shifted row, incorrect spacing or a focus ring around only the text area.
At narrower widths inspect clipping and scroll to all rows. Keep each step pair with its own number.

The desktop test compares relative centers and step extents within one pixel for rounding.
The border occupies one pixel per side on standard fields. Custom style has no border.
Check these remaining details by direct comparison in both modes.

- Page and box coordinates, margins, corner radii, border color, focus ring and blank space after Custom style.
- Font face, weight, baseline, actual placeholder ink, numeral alignment, grouping at rest and clipping.
- Glyph shapes, stroke weights, icon sizes, opacity, fills and the actual custom foreground.
- Unnamed overlays after Info, visible overflow during scrolling and narrow layouts.
- Separate dark theme comparison. This set has only a light capture.

Record dispatch counts separately. Neither the screenshot nor a stable draft proves that no event occurred.
