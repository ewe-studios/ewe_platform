# VirtualList visual checks

Use the original light image at 1141 × 1399 pixels. Coordinates start at its upper left.
Each pair gives horizontal position first. Bounds give width before height.
The measurements below describe the image. Allow one pixel for edge rounding in desktop comparisons.
The navigation ends at x 254. The title bar ends at y 33. The footer starts at y 1370.
Only the selected VirtualList page belongs to this check.

## Heading

[Kit heading](../../../../design/explorer-review/reference/light/84-virtuallist.jpg)

The white header spans x 255 through 1140. A thin pale gray rule closes it at y 135.
Both lines start at x 271, with a 16 pixel left margin.
The bold black sans serif title reads **VirtualList** near y 70.
The smaller regular gray description occupies one line near y 106.

> Add vertical or horizontal, or both scrollbars to a container, and use `virtual_list` to render a large number of items.

Reject missing backticks, a second heading, icons, truncation or wrapping at this width.

## Toolbar

[Kit controls](../../../../design/explorer-review/reference/light/84-virtuallist.jpg)

One right-aligned white group occupies (654, 152), approximately 471 × 24. Leave 16 pixels at the right.
Use rounded outer corners, a thin light gray outline and single shared dividers. Leave no gaps.
Center regular black sans serif labels vertically and horizontally. They appear smaller than the description.

| Closed control | Left edge | Right edge |
| --- | ---: | ---: |
| Dataset: Standard | 654 | 788 |
| Axis: Both | 788 | 870 |
| Top | 870 | 911 |
| Row 50 | 911 | 977 |
| Center 25 | 977 | 1059 |
| Bottom | 1059 | 1125 |

Reject arrows, icons, extra actions, missing labels, detached buttons or a second line.
Open Dataset and check Standard, Wide, Stress and Short in order.
Open Axis and check Both, Vertical and Horizontal in order.
Only the current choice has a check mark. Reopen after each change and check the new mark.
The image shows both menus closed. It does not establish popup dimensions or hover colors.

## Range

[Kit range](../../../../design/explorer-review/reference/light/84-virtuallist.jpg)

The opening image shows one regular black line, `Visible: 0..0`. Its type resembles the description in size.
Dark pixels occupy x 271 through 353 and y 190 through 202, inclusive.
These bounds use grayscale values below 155 on a scale from 0 through 255.
The glyphs end 23 blank pixel rows above the grid at y 226. The text element centers near y 197.
Keep the white background free of borders and icons. Align the line with the grid edge.
Reject a centered line, selection summary, extra spaces around the periods, or a range that stays empty after scrolling.

## Grid

[Kit grid](../../../../design/explorer-review/reference/light/84-virtuallist.jpg)

The square frame at (271, 226) measures 854 × 1128. Its right edge aligns with Bottom.
Leave 16 pixels above the footer. The first cell starts at (288, 243).
Columns advance 104 pixels. Rows advance 34 pixels. The last fully visible column starts at x 1016.
Rows 0 through 31 fit vertically. Row 32 starts at y 1331 and clips at the lower border.
Each row starts with `row: N`, where N is its zero-based index. Then show 1 through 7 and a sliver of column 8.
Use uniform light gray rectangles and centered small regular black text. White gaps separate cells.
Reject stripes, cell outlines, icons, selected rows, a column header, skipped numbers, duplicates and wrapped columns.
Reject stretched cells, missing padding, displaced rows or content painted outside the frame.
The still shows no persistent scrollbar tracks. Check the available bars during scrolling.

## Source dimensions and states

[Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs)
sets each cell to 100 × 30 logical pixels. It uses secondary fill, small text and the theme border.
The frame has a one pixel border. The list fills the remaining space with a minimum height of 16 root font units.
At a 16 pixel root font, padding and the main gap measure 16 pixels.
The toolbar gap measures eight pixels. Both cell gaps measure four pixels.
Keep the row label inside the horizontal scroll area.

| Choice | Rows | Numbered columns after the row label |
| --- | ---: | --- |
| Standard on open | 5000 | 1 through 99 |
| Wide | 100 | 1 through 99 |
| Stress | 500000 | 1 through 99 |
| Short | 5 | 1 through 9 |
| Standard after selection | 5000 | 1 through 29 |

At this width Short still scrolls horizontally. No vertical movement occurs.
Both shows each overflowing bar. Vertical and Horizontal select only the named bar.
Check Top, Row 50 from Bottom, Center 25 and Bottom against the [examples](../../features/03-story.md#scenarios).

## Manual observations

Check font family, weight, baseline, exact colors, border strokes, corner radii and painted clipping against the light image.
1. Start a fresh light gallery at 1141 × 1399 in each delivery mode.
2. Record the window before opening VirtualList. Open the page without scrolling or selecting a dataset.
3. Pause on the first painted page. Compare the [opening text](#range) with the light image at original size.
4. Check the left edge against the grid. Reject clipped digits, a single period, extra spaces or a missing caption.
5. Advance to the next render after layout. Expect `Visible: 0..34` before any scroll command.
6. Check that row 32 clips below and row 33 has no painted cells. The interval excludes row 34.
7. Choose Bottom and then Top. Check that the caption returns to `Visible: 0..34`.
8. Open each menu and verify the single check mark beside the active choice. Reject extra glyphs or controls.

If the display combines frames, record the first painted caption as unverified. The opening reply alone cannot prove first paint.
Check scrollbar fading and menu placement during interaction. No open menu or dark reference image exists here.
Named bounds and checked states alone cannot verify these details.

## Calculated intervals

At the measured size the inner height is 1094 pixels. A row advances 34 pixels.
Top reports `Visible: 0..34` after the range updates. Row 32 clips and Kit prepares row 33.
Row 50 from Bottom reports `Visible: 49..84`. Row 49 intersects the leading padding and Kit prepares row 83.
Bottom on Standard reports `Visible: 4967..5000`. The upper bound excludes row 5000.
These values follow the [base layout](../../research/01-source.md). The opening image shows only the initial value.
