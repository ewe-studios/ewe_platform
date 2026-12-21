# Switch visual checks

Compare both original Kit images at Medium. Each image measures 1141 × 1399 pixels.
All coordinates below are approximate screenshot pixels from the top left.
Each box lists left, top, width and height. Text anchors mark visible ink.
Use the content column for alignment when the host frame differs.

## Source dimensions and styles

See the [Kit control and story](../../research/01-source.md).
The story uses a full-width column with gap_3.
Each outlined group has a large theme radius, centered content and hidden horizontal overflow.
The section row wraps with gap_4. The title uses medium weight.
The description uses extra-small muted text below it with gap_1.
Use the theme border, a white surface and dark text in light mode.
Use a near-black surface, pale text and a dark gray border in dark mode.
Each outline measures about one pixel in the captures. Keep the area outside each card empty.

| Source size | Track in logical pixels | Circular thumb diameter | Inset |
| --- | --- | --- | --- |
| XSmall and Small | 28 × 16 | 12 | 2 |
| Medium | 36 × 20 | 16 | 2 |
| Large | 44 × 24 | 20 | 2 |

The pill track never shrinks. On places the thumb at right. Off places it at left.
Use the primary track for on and the neutral switch track for off.
The thumb stays opaque, white in light mode and near-black in dark mode.
Disable a track at half opacity and mute its label. Keep the thumb opaque.
No section contains an icon, check mark, navigation arrow or decorative image.
Reject missing, reordered, duplicate or extra rows, headings, descriptions, badges and controls.
Reject clipping, unintended line breaks, misplaced dividers and tracks that stretch or change size with text.

## Page and size

[Light](../../../../design/explorer-review/reference/light/73-switch.jpg) · [Dark](../../../../design/explorer-review/reference/dark/73-switch.jpg)

The content starts after the sidebar at x=255. The header ends at y=135.
Align the bold “Switch” at (271,61) with the muted “Turn a setting on or off.” at (271,100).
Inset the column 16 pixels on both sides. Place one thin rounded “Size: Medium” button at (1020,152,105,24).
Center its regular text. Show no arrow or adjacent status, counter or reset button.
The source menu lists XSmall, Small, Medium and Large in order. Mark only the selected item.
Reject a left-aligned button, four exposed choices or a stale size caption.

## Default

[Light](../../../../design/explorer-review/reference/light/73-switch.jpg) · [Dark](../../../../design/explorer-review/reference/dark/73-switch.jpg)

Place “Default” at (271,192) and “Switches work well in a compact settings list.” at (271,215).
The frame measures (271,239,854,206). Center a rounded card at (442,256,512,172).
The source uses w_128, a one-pixel border, p_4 per row, gap_6 minimum between columns and gap_1 between text lines.
Use two equal rows with one full inner divider at y=341. Inset text and tracks 16 pixels inside the border.
Align medium titles and small muted help at x=459. Keep each string on one line.

| Title and top | Help and top | Track origin and state |
| --- | --- | --- |
| Product updates, 280 | New features and release notes., 309 | (901,289), on |
| Security alerts, 365 | Important activity on your account., 394 | (901,374), off |

Center tracks vertically beside both lines. Reject leading tracks, separate help rows or mismatched right edges.

## Long labels

[Light](../../../../design/explorer-review/reference/light/73-switch.jpg) · [Dark](../../../../design/explorer-review/reference/dark/73-switch.jpg)

Place “Long labels” at (271,485) and “Long setting names wrap while the track keeps its size.” at (271,507).
The outer frame spans x=271–1124 and y=532–711 inclusive. It measures 854 × 180 pixels.
Center a rounded card at (538,549,320,146). Its final row of pixels is y=694.
The source fixes width at 320 logical pixels with a one-pixel border and p_4 per row.
Place one horizontal divider at y=621. Leave 16 pixels inside the border and eight between track and label.
Align each track with the first line. Use regular input text at x=599 with about 20 pixels between lines.

| Track origin and state | First line | Second line |
| --- | --- | --- |
| (555,566), off | Automatically transcribe | downloaded episodes |
| (555,638), on and unavailable | Automatically download new | episodes |

Reject ellipses, centered tracks between lines, a third line at Medium or text crossing the border.

## Disabled

[Light](../../../../design/explorer-review/reference/light/73-switch.jpg) · [Dark](../../../../design/explorer-review/reference/dark/73-switch.jpg)

Place “Disabled” at (271,752) and “Unavailable switches preserve their current value.” at (271,775).
The frame measures (271,799,854,54). Center one row with 16 pixels of inner vertical space on each side.
The source uses w_128 and a second control of 200 logical pixels.
Both tracks are on and unavailable. Place the bare track at (572,816) and the next at (624,816).
Leave 16 pixels between controls. Place regular muted “Airplane mode” at (668,820) on one line.
Include the trailing space of the second control when centering. Reject a visible first label or stacked rows.

## Color

[Light](../../../../design/explorer-review/reference/light/73-switch.jpg) · [Dark](../../../../design/explorer-review/reference/dark/73-switch.jpg)

Place “Color” at (271,893) and “Semantic colors can reinforce the setting state.” at (271,916).
The frame measures (271,940,854,54). Center a single row with 16 pixels of inner vertical space on each side.
Use 16 pixels between controls. Place each regular single-line label eight pixels after its track at y=961.

| Track origin | Label and left | Appearance |
| --- | --- | --- |
| (522,957) | Success, 566 | On, success green |
| (637,957) | Destructive, 681 | Off, neutral. Use danger red when on |
| (772,957) | Disabled, 816 | On, faded success green and muted text |

Reject full-strength disabled green, red while off, reversed order or another card below this row.

## Track and thumb colors from Kit

The [default theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json) selects these [palette values](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json).
The [theme fallback](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/schema.rs#L1016-L1017) gives the thumb the surface color.
Each hexadecimal value gives the red, green and blue channels before blending.

| Paint | Default Light | Default Dark | Opacity |
| --- | --- | --- | --- |
| Surface and thumb | #FFFFFF | #0A0A0A | 100% |
| Off, including Success and Destructive | #D4D4D4 | #404040 | 100% |
| Ordinary on | #171717 | #FAFAFA | 100% |
| Download, bare switch and Airplane mode | #171717 | #FAFAFA | 50% |
| Success on | #22C55E | #4ADE80 | 100% |
| Disabled in Color | #22C55E | #4ADE80 | 50% |
| Destructive on | #EF4444 | #F87171 | 100% |

## Screenshot samples

These measurements come from the compressed [light](../../../../design/explorer-review/reference/light/73-switch.jpg) and [dark](../../../../design/explorer-review/reference/dark/73-switch.jpg) images.
They show the visible result after blending and compression. Use the source table for exact paint checks.
Each pair lists the left and right sample, in that order.

| Row | Sample coordinates | Light | Dark |
| --- | --- | --- | --- |
| Product updates | (909,299), (927,299) | #171717, #FFFFFF | #F9F9F9, #0A0A0A |
| Security alerts | (911,384), (927,384) | #FEFEFE, #CECECE | #0B0B0B, #383838 |

At y=967, Success at x=529 measures #49BB5B in light and #60D779 in dark.
Disabled at x=779 measures #91DEA8 in light and #336740 in dark.
Reject a gray success track, a thumb that blends into its track or identical green intensity on both switches.

## Manual checks after the desktop assertions

1. Open Switch in English at 1141 × 1399 with Medium selected. Use normal motion and Default Light.
2. Compare the header, four frames, two cards and each divider against the light image at actual size.
   Check the coordinates above. Trace each rounded corner and reject gaps, square corners or double strokes.
3. Compare every title, description, label and help line above. Match the weight, size, contrast and line breaks.
   Reject extra icons, hidden words, a visible bare label or any text over a track.
4. Open Size. Check the four names in order and one visible check mark beside Medium.
   Choose each size and reopen the menu. The check mark follows the caption. Return to Medium.
5. Use Tab to focus Security alerts. Check that the focus ring surrounds only the track.
   Press Space twice. The thumb travels right and then left. The ring stays visible and the row stays still.
6. Click “downloaded episodes” on the second line. Only transcription turns on. Click again to restore it.
   Click “episodes” in the unavailable row and “Airplane mode”. Both thumbs stay right.
7. Click Success and Destructive separately. Wait for each thumb to stop and compare both ends with the color table.
   Restore each value. Check that Disabled stays faded green throughout and its thumb remains opaque.
8. Reduce the window width until the Color row wraps. Check reading order, fixed track sizes and unclipped labels.
   Restore the original width. The three controls return to one row with the gaps above.
9. Repeat in Default Dark with the dark image. Repeat both themes on local and in-process server desktops.
10. Record the theme, mode, size, row and capture for each difference. Leave the check open for any mismatch.

The desktop checks inspect solid rectangles with reduced motion. They cannot verify final glyphs, icon absence, rounded edges or intermediate animation frames.
The manual checks also cover focus shape, the menu glyph, wrapped label hit areas and final compositing.
