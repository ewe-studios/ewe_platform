# Scrollbar visual checks

Use [the original light image](../../../../design/explorer-review/reference/light/59-scrollbar.jpg) at 1141 × 1399 pixels.
Coordinates start at the upper left. Each rectangle gives left, top, width and height in image pixels.
Allow one pixel for edge rounding. The color samples describe the compressed image only.
The left rail ends at x 254. The page starts at x 255 and ends above the footer at y 1370.
The selected Scrollbar entry sits between Reveal Tab Focus and Select at approximately (12, 564, 230, 28).
The pointer belongs to the capture.

## Page heading

[Kit heading](../../../../design/explorer-review/reference/light/59-scrollbar.jpg) occupies the white area from y 34 through 135.
The bold black “Scrollbar” starts near (271, 61).
The smaller regular gray “Add scrollbar to a scrollable element.” starts near (271, 100).
Both lines align 16 pixels inside the page. A thin gray rule spans the page at y 135.
Reject wrapping, truncation, icons, extra headings or a centered title.

## Options

[Kit toolbar](../../../../design/explorer-review/reference/light/59-scrollbar.jpg) has one button at approximately (1056, 152, 69, 24).
Its right edge aligns with the list. Leave 16 pixels above and below.
Center regular dark “Options” on white inside a thin light gray rounded outline.
Reject an arrow on the button, a second button, a status label or an open menu at rest.

Source rules come from `crates/story/src/lib.rs` and `crates/component/src/menu/popup_menu.rs`.
The toolbar fills the width and groups controls at the right. The popup uses the top right anchor.
Use the theme popup surface, border and foreground. Center small text vertically.
The menu uses one spacing unit of padding and half a unit between rows.
Each row has half the root font size as horizontal padding.
Show Dataset above Placement. Put a muted ChevronRight on the right of each English label.
Open one submenu at a time. Show exactly one Check on the left of the current choice.
Dataset lists Standard, Wide, Stress, Short. Placement lists TopLeft, TopRight, BottomLeft, BottomRight.
Start with Standard and BottomRight. Reject duplicates, missing choices, stale marks or a changed selection in the other group.
The image shows the closed state only.

## List and tracks

[Kit list](../../../../design/explorer-review/reference/light/59-scrollbar.jpg) has a square gray frame at (271, 192, 854, 1162).
Leave 16 pixels at the left, right and bottom. The list fills the remaining height.
Gray strips start at x 284 and clip at the right border.
The first row starts at y 197. Its gray strip spans y 201 through 239, a height of 39 pixels.
White fills y 240 through 250. The second strip starts at y 251.
Each subsequent strip starts 50 pixels lower. Regular black labels start at x 292, vertically centered in the strips.
Show Item 0 through Item 22 once each, in order. The next strip shows only y 1351 and 1352.
The bottom border occupies y 1353. White resumes at y 1354.
The sampled gray at (550, 225) is #e1e1e1. The gap at (500, 245) is #ffffff.
Reject icons, row outlines, alternating colors, additional columns, wrapped labels, a visible Item 23 label or permanent bars in this resting image.

### Source dimensions and states

[Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs) uses a one pixel theme border.
The vertical stack uses four spacing units between children.
The list has three units of horizontal padding and one unit of vertical padding.
Each row has one unit above its secondary background. Small text has two units of padding.
At four pixels per unit these values give 16, 12, 4 and 8 pixels respectively.
Keep the full row width outside the clip. Render the visible range.

| Dataset | Rows | Last label | Row width × height in logical pixels |
| --- | ---: | --- | --- |
| Standard | 5000 | Item 4999 | 3000 × 50 |
| Wide | 100 | Item 99 | 10000 × 50 |
| Stress | 500000 | Item 499999 | 10000 × 50 |
| Short | 5 | Item 4 | 10000 × 50 |

[Kit base](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/scrollbar.rs) uses both axes.
Theme styles can override the 16 pixel track, 48 pixel minimum thumb length and 6 pixel normal or 8 pixel active thickness.
Use theme track and thumb colors. During scrolling, keep each thumb inside its track.
TopLeft and TopRight put the horizontal track above the rows. BottomLeft and BottomRight put it below.
Left and Right select the vertical edge. Reject swapped axes, misplaced corners, incorrect thumb travel or list displacement.
Short has horizontal overflow only at this size. Reject vertical travel or another row.

## Check painted rows and clipping

1. Open Scrollbar in English on the local desktop. Select the light theme and use 1141 × 1399 pixels.
2. Start at both origins with Standard and BottomRight. Close Options and move the pointer outside the frame.
3. Compare the [Kit list](../../../../design/explorer-review/reference/light/59-scrollbar.jpg) at original size. Inspect x 550 from y 201 through 251.
4. Check all 23 strips at (550, 225 + 50 × row number). Reject any alternating shade.
5. Check the white gaps at (500, 245 + 50 × row number). Reject merged rows and colored gaps.
6. Magnify the bottom edge without smoothing. Inspect x 292 through 360 from y 1351 through 1369.
7. Reject any Item 23 lettering inside the strip, over the border or below the frame.
8. Scroll down one row. Check that Item 23 now appears once and Item 0 leaves the frame.
9. Repeat on the in-process server. Record the route, capture, coordinates and each mismatch.

The driver combines visible solid rectangles over white at each sample center.
It checks identical strip colors within two channel levels of the compressed gray sample and requires white gaps.
It checks the last label bounds and the bottom strip. Text paint and final screen pixels still need the manual comparison.

## Remaining visual evidence

The local and in-process server checks use named bounds, text, icon sources, painted borders and pointer input.
The current panel lacks the Kit menus, label targets and named tracks and thumbs. These checks await product work.
Inspect font family, weight, size, text baseline, shade, corner radius, strip paint, clipping and icon artwork visually.
Check exact menu bounds, popup border, hover colors, thumb thickness, fade timing and corner clearance during interaction.
Check the full inventory for unnamed extras. Named queries cannot enumerate every child.
Confirm that Stress renders only the visible range with a separate rendering trace.
No dark, open-menu, active-track or scrolled Kit capture exists here. Leave those image comparisons open.
