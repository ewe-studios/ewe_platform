# Calendar visual checks

Compare both 1141 × 1399 Kit captures. Coordinates start at the top left.
All capture measurements below use approximate image pixels. The first two numbers give the left and top edges.
The next two give width and height. Use the same scale for comparison.

## Page

The left rail ends at x 254. The content starts at x 271 and ends at x 1125.
The bold Calendar title starts near y 60. The muted description starts near y 100.
It reads “A calendar to select a date or date range.” The divider runs at y 135.
Keep all three frames 854 pixels wide. Leave about 40 pixels from each frame bottom to the next heading.
Reject an example chooser, a fourth section, reset buttons, repeated titles, or missing descriptions.

## Source dimensions and shared styles

The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs) sets a vertical gap of `gap_3`.
It uses `w_128` on the first and last sections.
The [section](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L431) uses an outline, centered content, and a bottom margin of `mb_6`.
Use a medium heading and muted `text_xs` description with `gap_1` between them.

The [themed calendar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/time/calendar.rs) sets 248 logical pixels per month.
Use `border_1`, theme border color, `radius_lg`, `p_3` padding and `gap_0p5`.
Center each day in a rounded `size_8` cell. Use `text_sm` for dates and medium `text_sm` for month and year.
Use normal muted `text_xs` for Su Mo Tu We Th Fr Sa.
Use one pair of `size_4` icons per section. ChevronLeft goes first and ChevronRight goes last in English.
Reverse the icons for right-to-left text. Reject text arrows, duplicate pairs and missing arrows.

Both outlines use fine light gray on white or charcoal on near black.
Use dark dates in light mode and near-white dates in dark mode. Mute dates outside the month.
Use accent fill for today and primary fill for selection. Use secondary hover only on enabled inactive dates.
Both captures highlight December 15. The executable cases set today to December 16 and start without a selection.
Do not infer a selected date from the capture.

## Today and selection colors

The [Kit theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json) names each [neutral color](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json).
These values come from the source. The compressed images show placement.

| State | Light fill | Light text | Dark fill | Dark text |
| --- | --- | --- | --- | --- |
| Today without selection | `#f5f5f5` | `#171717` | `#262626` | `#fafafa` |
| Selected day, including today | `#171717` | `#fafafa` | `#fafafa` | `#171717` |

Fill only the date cell. Selecting December 15 preserves the accent on December 16.
Selecting December 16 replaces its accent with the primary pair.
In Disabled dates, Wednesday December 16 keeps the accent pair at half opacity.
The driver checks the painted fill, its bounds and the configured foreground. Check final text opacity manually.

## Single month

[Light](../../../../design/explorer-review/reference/light/11-calendar.jpg) · [Dark](../../../../design/explorer-review/reference/dark/11-calendar.jpg)

Place “Single month” at (271, 155) and “Single-date selection.” at (271, 178).
Frame (271, 203, 854, 286) surrounds calendar (574, 220, 248, 252).
Keep equal side margins of 303 and top and bottom margins of 17.
Center the arrows at x 603 and 793 on y 249. Put December and 2026 between them on one line.
Center weekdays on y 283. Place five rows from November 29 through January 2 at y 315 through 443.
Use a 32-pixel pitch on both axes. December 15 sits at (667, 379).
Reject clipping, blank adjacent dates, a second header, or an offset Tuesday column.

## Multiple months

[Light](../../../../design/explorer-review/reference/light/11-calendar.jpg) · [Dark](../../../../design/explorer-review/reference/dark/11-calendar.jpg)

Place “Multiple months” at (271, 529) and “Three months shown together.” at (271, 552).
Frame (271, 576, 854, 332) surrounds one calendar (326, 593, 744, 298).
Leave 55 on each side and 17 above and below.
Center arrows near (355, 629) and (1041, 629).
Place December, January and February near x 523, 702 and 877 on y 618.
Place 2026, 2027 and 2027 directly below on y 641.
Center the three grids near x 459, 699 and 939. Each uses 32-pixel spacing.
December repeats the first grid with weekdays at y 686 and the accent at (427, 782).
January shows December 27 through February 6 in six rows. Its weekdays sit at y 670.
February shows January 31 through March 6 in five rows. Its weekdays sit at y 686.
Reject equal top edges for the five-row and six-row weekday bands.
Keep all grids inside one outline. Reject wrapping, gaps between separate cards and clipping at reference width.
At narrow widths scroll horizontally to February without moving the page or either other example.

## Disabled dates

[Light](../../../../design/explorer-review/reference/light/11-calendar.jpg) · [Dark](../../../../design/explorer-review/reference/dark/11-calendar.jpg)

Place “Disabled dates” at (271, 947) and “Recurring unavailable weekdays.” at (271, 970).
Frame (271, 995, 854, 286) surrounds calendar (574, 1012, 248, 252).
Use the Single month layout and content 792 pixels lower. Keep 303 on each side and 17 above and below.
Center the arrow pair and December 2026 on y 1041. Weekdays sit at y 1075.
Place five rows at y 1107 through 1235. The accent sits at (667, 1171).
Mute Sunday, Wednesday and Saturday at half opacity. Reject muted enabled weekdays, hidden dates and selectable blocked cells.
Keep the final row inside the border. Scroll the page vertically to reach it in short windows.

## Manual comparisons still required

Check both themes for exact text weight, size, line height, corner radii, outlines, opacity and foreground and fill colors.
Compare page offsets, caption gaps, the three stacked month labels, weekday baselines, hover fill and reversed icons manually.
Check all adjacent dates and any extra unnamed controls. Verify narrow scrollbar appearance.
The driver needs named section descriptions, wide titles, adjacent dates and icon images for its corresponding assertions.
Missing targets fail those assertions. The current gallery also needs an injected reference day for repeatable December checks.
