# TimeField visual checks

[Light Kit image](../../../../design/explorer-review/reference/light/79-timefield.jpg) · [Story source](../../research/01-source.md) · [Actions](gallery.feature)

## Measured screenshot pixels

The image measures 1141 × 1399 pixels. Coordinates start at the upper left.
Each rectangle gives left, top, width and height in pixels. Values approximate the visible edges.
Text anchors give the top of visible letters. They exclude line spacing.

The sidebar ends at x=254. The white content starts at x=255. Both content margins measure about 16 pixels.
The bold black title `TimeField` starts near (271,61).
The gray line at (271,100) reads “Edit a time of day segment by segment, on a 24-hour or 12-hour clock.”
A horizontal rule crosses the pane at y=135.
The white rounded button `Size: Medium` occupies (1020,152,105,24). Its thin gray edge aligns with the right side of each box.
It has no visible arrow. Leave the area below the last box empty.

The following rules apply to every row. Use a medium gray heading and a smaller gray description where specified.
Align both at x=271. Keep each line unbroken at this width.
Use one white rounded box with a thin pale gray outline. Center the field horizontally with about 17 pixels above it.
Leave about 40 pixels from each box bottom to the next heading's ink.
Use dark equal-width digits, centered vertically, with a colon between numeric segments.
Use a white rounded field with a thin gray border unless the row changes it.
Do not show a clock, calendar, spinner, reset button or other icon in any row.
Reject clipping, overlap, horizontal overflow, duplicate fields, extra labels and missing segments.

| Order and image | Heading and description top | Box | Field | Exact content and exceptions |
| --- | --- | --- | --- | --- |
| 1 [Default](../../../../design/explorer-review/reference/light/79-timefield.jpg) | 192, 215 | 271,239,854,101 | 668,256,59,32 | Up/Down change the selected segment; digits type it and move to the next. |
| 2 [With seconds](../../../../design/explorer-review/reference/light/79-timefield.jpg) | 380, 403 | 271,427,854,66 | 655,444,86,32 | Set the precision to edit seconds as well. |
| 3 [12-hour clock](../../../../design/explorer-review/reference/light/79-timefield.jpg) | 533, 556 | 271,580,854,66 | 653,597,89,32 | An AM/PM segment follows the time; type a or p to set it. |
| 4 [Disabled](../../../../design/explorer-review/reference/light/79-timefield.jpg) | 686, none | 271,714,854,66 | 668,731,59,32 | Omit the description and its space. |
| 5 [Invalid](../../../../design/explorer-review/reference/light/79-timefield.jpg) | 820, 843 | 271,867,854,66 | 668,884,59,32 | Show a validation result from the owner. |

1. Default shows `09:30`. Center the smaller gray report `Value: 09:30:00` near (698,312). No other row has a report.
2. With seconds shows `09:30:00`. Require two colons. Reject a period after seconds.
3. The 12-hour clock shows `09:30 AM`. Leave a small gap before the uppercase period. Reject a second colon.
4. Disabled shows `09:30` with faded digits, a light gray fill and a faint edge. Reject focus or edits.
5. Invalid shows `09:30` with dark digits and a red edge. Keep it editable. Do not add a recovery message.

## Source dimensions and states

The [section helper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L443) centers content and hides horizontal overflow.
It uses `gap_1` for the heading group, `text_xs` for descriptions and `mb_6` below sections.
The story uses `gap_3` between sections and between Default and its `text_sm` report.
The [size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L612) lists XSmall, Small, Medium and Large.
The [height rules](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sizing.rs#L281-L290) use `h_5`, `h_6`, `h_8` and `h_11`.
At a 16-pixel root these give 20, 24, 32 and 44 logical pixels.
The [field renderer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/time/time_field.rs#L107-L148) uses a one-pixel border and the theme radius.
It uses `px_1` inside the field, `px_0p5` inside segments and `ml_1` before the period.
Medium uses small text. Disabled uses half opacity. Invalid uses the danger border.
Focus adds a ring. Selection fills only the active segment with the theme selection color.

## Review limits

The desktop checks allow two logical pixels for measured dimensions and relative positions.
Reject shifted centers, incorrect heights, reordered rows and wrong widths even when the text matches.
Compare absolute pane margins, title and description anchors and corner radii manually against the image.
Inspect font weight, glyph sizes, colon spacing, period gap, exact colors, disabled opacity, focus ring and selection fill directly.
Check unnamed icons, separators, extra rows, menu order, selected choice, clipping and overflow by sight.
The driver checks known names only. It cannot count change events or prove accessibility announcements.
Check those separately with event and accessibility evidence. Check preview separately.
The light image gives no dark, narrow, focused or open-menu reference.

## Glossary

AM means before noon. PM means after noon. XSmall means extra small.
A segment is one editable part of a time. The period is the AM or PM segment.
