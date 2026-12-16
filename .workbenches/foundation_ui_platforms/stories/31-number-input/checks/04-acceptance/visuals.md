# NumberInput visual checks

## Light capture

Use the [local Kit image](../../../../design/explorer-review/reference/light/49-numberinput.jpg) at 1141 × 1399 pixels.
The origin is the top left. Coordinates below are approximate screenshot pixels. Right and bottom edges exclude the next pixel.
Use the full image origin. Do not recenter the content on the first row. Keep one scale for all six rows.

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

## Executable measurements

Set the desktop viewport to 1141 × 1399. Convert painted coordinates to logical pixels with the desktop scale factor.
Use the full viewport origin. The section centers are (698, 236), (698, 389), (698, 538), (698, 687), (698, 840) and (698, 993).
Check each painted box and field against the table. Compare each pair of step controls with both painted centers.
Reject a common shift of two pixels even when all relative gaps agree.
Allow one pixel for edge and size rounding. Require one pixel on each outline and zero on the custom field.
The outer field spans 512 pixels. Its buttons span 510 pixels together with the editable area inside the standard border.

These target sizes follow the source layout at capture scale. The image shows the ink and frames only.

| Rows | Minus and Plus each | Editable area excluding Info | Step centers along the horizontal axis |
| --- | --- | --- | --- |
| Default, Disabled, Range, Number format | 32 × 30 | 446 × 30 | 459 and 937 |
| Suffix | 24 × 22 | 442 × 22 | 455 and 941 |
| Custom style | 32 × 32 | 448 × 32 | 458 and 938 before rounding |

The [text button](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L193-L195) omits normal button padding.
The [extra-small icon](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/icon.rs#L264-L270) uses `size_3`.
Check a 12 × 12 Info box at x 909–921 and y 532–544.
Leave eight pixels before the right step target. Reject a smaller or larger input, Info box or step target outside tolerance.

## Manual checks in Local and signed Server modes

1. Open Components, then NumberInput in English with the light theme. Scroll to the top and move the pointer away.
2. Capture the full viewport at 1141 × 1399. Overlay the Kit image at original size without shifting either image.
3. Compare the title, rule, heading tops, description tops and text with the table. Reject clipped letters or changed line breaks.
4. Compare rounded corners and border tones at each frame. Check white margins and empty space below y 1026.
5. Inspect the centers at full scale. Compare each Minus stroke, Plus cross and Info circle with the linked row.
6. Read Unsized Integer in muted gray. Confirm the resting amount reads 1234.56 and the dark custom digits read 0.9.
7. Compare Disabled with Default. Check faded digits and both faded steps. Check only the Range Plus fades at 10.
8. Focus Default. Check that the colored focus border encloses both buttons and the number.
9. Type 25 in Suffix and click Info. Check that 25 remains and no overlay or extra line appears.
10. Resize to 640 × 760. Scroll from Default to Custom style. Reject clipped text, missing controls or overlapping rows.
11. Record the mode, viewport and first differing pixel region. Keep dark comparison open until a dark Kit image exists.

Count value changes with a separate event recorder. Increase Range from 9 to 10 twice in succession.
Expect one change after the first press and no additional change after the second. The desktop draft cannot prove event counts.
