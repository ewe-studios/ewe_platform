# DatePicker visual comparison

## Measured Kit pixels

Both original light images measure 1141 × 1399 pixels. Coordinates start at the top left.
Ranges include both ends. Text bands describe visible ink. Compression can change the outer pixels.
The sidebar ends at x 254. The main title starts near x 271 at y 61.
The bold black title reads **DatePicker**. The gray line at y 99 reads “A date picker to select a date or date range.”
The header ends at y 135. The first image shows “Size: Medium” at the right above Default.
The lower image scrolls content up by 139 pixels. The header and bottom bar stay fixed.
The bottom bar starts at y 1370. Scroll vertically to reveal the final field.

Apply these measurements to each section below.

- Align regular gray headings and smaller gray descriptions at x 271. Keep both on separate single lines.
- Use white panels with thin light gray rounded borders at x 271 and 1124. Leave 16 pixels at the right edge.
- Center each field at x 697.5. Its edges are x 558 and 837. Leave 286 pixels inside each panel on both sides.
- Leave 16 white pixels above the first field inside the border. Leave 16 below the last field in groups without reports.
- Use a thin pale rounded frame on white except in Custom style. Start text near x 570. Center it vertically.
- Use dark values, muted prompts and small gray Calendar icons at x 816–825. A clear cross occupies x 817–824 instead.
- Center muted reports below their group at x 697. Keep each value on one line. Never overlap the icon or clip a date.

| Order and image | Heading and description top | Panel and field rows | Exact description and initial contents |
| --- | --- | --- | --- |
| 1 [Default](../../../../design/explorer-review/reference/light/21-datepicker.jpg) | 191, 214 | 239–339, field 256–287 | Single-date selection with presets and clear action. • `2026/12/15` with cross. Report `Value: None` at 306–316. |
| 2 [Date and time](../../../../design/explorer-review/reference/light/21-datepicker.jpg) | 379, 402 | 427–615, fields 444–475, 488–519, 532–563 | Edit the time of day below the calendar; changes apply as you make them. • `2026/12/15 11:10`, `With seconds`, `12-hour clock`. Three Calendar icons. One `Value: None` at 582–592. |
| 3 [Disabled dates](../../../../design/explorer-review/reference/light/21-datepicker.jpg) | 655, 678 | 703–856, fields 720–751, 764–795, 808–839 | Matchers can block intervals, ranges, or custom dates. • `2026/12/15`, `2026-12-14`, `2026/12/15`. Three active openers with Calendar. |
| 4 [Date range](../../../../design/explorer-review/reference/light/21-datepicker.jpg) | 897, 919 | 944–1009, field 961–992 | Two months with range presets. • `2026/12/15 - 2026/12/19` with cross. |
| 5 [Empty range](../../../../design/explorer-review/reference/light/21-datepicker.jpg) | 1050, 1072 | 1097–1162, field 1114–1145 | Empty range with presets. • `Range mode picker` with Calendar. |
| 6 [Year range](../../../../design/explorer-review/reference/light/21-datepicker.jpg) | 1203, 1226 | 1250–1315, field 1267–1298 | Custom year range. • `Select birthday` with Calendar. |
| 7 [Custom style](../../../../design/explorer-review/reference/light/21-datepicker-page2.jpg) | 1216, 1239 | 1264–1329, field 1281–1312 | Appearance-free input. • `Without appearance` with Calendar. Use a flat light gray rectangle without the normal rounded input frame. |

The [lower view](../../../../design/explorer-review/reference/light/21-datepicker-page2.jpg) shows 11:32 in the minute field. Keep this capture time separate.
Reject missing, extra or reordered sections, fields, reports and icons. Reject shifted centers, unequal widths and collapsed gaps.
Reject visible presets, calendar grids, change counters or separate action rows in the closed view.

## Source dimensions and states

The [story](../../research/01-source.md) sets each field to 280 logical pixels. The two three-field stacks use gap_3.
At the captured scale, the fields measure 280 × 32 pixels with 12 pixels between rows.
Input heights use 5, 6, 8 and 11 spacing units. Each unit measures four pixels at this scale.
The story sets section width with w_128. Use the measured panel bounds above for the gallery layout.
Check [open states and changes](check.md) separately. Neither still shows an open calendar.

## Manual observations

Compare actual captures for typeface, weight, color, frame radius, shadow, fill, icon strokes and clipping.
Check the fixed header, scroll bar, footer, focus ring and mirrored navigation arrows visually.
Count all visible items, including unnamed duplicates. Inspect the open range highlight and the time editor below the calendar.
The desktop driver cannot prove these details from named bounds or image keys.
