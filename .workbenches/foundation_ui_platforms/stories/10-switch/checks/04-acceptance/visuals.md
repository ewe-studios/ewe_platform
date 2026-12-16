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
The frame measures (271,532,854,180). Center a rounded card at (538,549,320,146).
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

## Remaining visual proof

Inspect both captures against a fresh render. Record each difference by section and theme.
The desktop assertions do not establish font family, weight, glyph size, line breaks, exact colors, border radii or stroke continuity.
Inspect text contrast, muted opacity, visible labels, absent icons, exact frame margins, overflow and every text anchor above.
Check the open menu, check mark, focus ring, label hit areas and narrow reflow interactively.
The still images show only the closed Medium menu and initial values.
