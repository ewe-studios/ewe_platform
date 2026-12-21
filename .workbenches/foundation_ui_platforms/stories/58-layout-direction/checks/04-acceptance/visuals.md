# Layout Direction visual checks

Use the [original light capture](../../../../design/explorer-review/reference/light/40-layout-direction.jpg) at 1141 × 1399 pixels.
The capture shows left-to-right layout only. Coordinates start at the image top left.
Each rectangle gives the left edge, top edge, width and height in image pixels.
Measurements are approximate. Text coordinates locate visible letters. Compression can change color samples.

## Page

[Kit page](../../../../design/explorer-review/reference/light/40-layout-direction.jpg)

The white content starts at x 255 after the sidebar. Leave 16 pixels on each side.
The bold black “Layout Direction” starts near (271, 61). Its letters are about 19 pixels high.
The muted gray line at (271, 100) reads “Right-to-left layout follows one global direction for the whole app.”
A thin gray divider crosses the page at y 135. Keep both lines separate and complete.
Do not add a page icon, duplicate title or third section.

## Direction

[Kit Direction](../../../../design/explorer-review/reference/light/40-layout-direction.jpg)

- Place the medium gray “Direction” at (271, 155). Place the smaller muted description at (271, 179).
- Use “One global setting; components never take a per-instance direction.”
- The white rounded box measures (271, 203, 854, 66). Use a thin pale gray outline.
- Center one row near (698, 236). Leave about 16 pixels above and below the button.
- Place muted “Left to right” near (566, 230). Leave about 12 pixels before the button.
- Draw “Switch to Right to Left” in dark text inside a white outlined button at (663, 220, 166, 32).
- Use no icon. Reject a filled button, extra switch, wrapped caption, clipped text or a row against either edge.
- After activation, place “Right to left” to the right of “Switch to Left to Right”. Mirror the application header too.

## Arabic Form

[Kit Arabic Form](../../../../design/explorer-review/reference/light/40-layout-direction.jpg)

Place the medium gray “Arabic Form” near (271, 321), about 52 pixels below the first box.
The rounded white box measures (271, 349, 854, 420). Its thin top border samples near #dfdfdf.
Center the inner column from x 418 to 978. Leave about 147 pixels on each side.

| Group in reading order | Measured placement and appearance |
| --- | --- |
| Tabs | Start الحساب, الملف الشخصي and الإعدادات near x 418, 479 and 581 at y 378. Underline only الحساب in dark ink from x 418 to 463 at y 401. Extend the pale rule to x 978. |
| Name | Place medium الاسم at (418, 425). Show مرحبا بالعالم in the white input at (418, 448, 560, 32). Use a thin gray rounded border and about 10 pixels of inset. Clearing reveals الاسم الكامل. |
| Search | Match the name border at (418, 496, 560, 32). Center the dark Search magnifier near (436, 512). Place muted بحث… beside it. Start empty. |
| Notifications | Align medium الإشعارات near (418, 551) above small muted تلقي التحديثات حول نشاط حسابك. near (418, 580). Center the on switch at (960, 570). Its dark 36 × 20 track has a white thumb on the right. |
| Volume | Place medium مستوى الصوت near (418, 621). The rounded track spans x 418 to 978 at y 659. Center the white outlined thumb near x 586 at 30 percent. The filled and empty segments sample near #181818 and #cccccc. Show no number. |
| Remember | Place an empty outlined 16 × 16 square near (418, 688). Leave about 8 pixels before تذكرني. |
| Actions | Start at y 720. Draw حفظ in white on a dark 48 × 32 button at x 418. Draw إلغاء on an outlined white 46 × 32 button at x 474. Start the borderless التالي button near x 528. Place ChevronRight near (547, 736) before the text. Leave about 16 pixels below the row. |

Reject missing or extra rows, repeated tabs, several underlines, narrow fields, shifted edges, overlaps and horizontal spill.
Reject Overview, Details, Reset and result messages. Keep each Arabic word intact.
After the change, place the search prefix on the right. Use ChevronLeft and reverse the horizontal groups.
Restore the original geometry on return. Do not reset edited values.

## Source dimensions and behavior

The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L75-L199) sets the inner width to 560 logical pixels.
The volume range is 0 through 100. The initial value is 30.
The outer stack uses `gap_6`. Direction uses `gap_3`. The form uses `gap_4`.
Label groups use `gap_1`. Volume and actions use `gap_2`.
The [section wrapper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L393-L443) adds `mb_6`, centered content, a large theme radius and hidden horizontal overflow.
These style names do not specify measured image pixels.

## Review outside the automated checks

Compare the page margins, divider, section outlines, radii, padding, text baselines, font weight, colors and wrapping by eye.
Check the selected underline, both placeholders, label association, Arabic shaping, track fill, thumb shape, check mark and button styles.
Inspect actual icon strokes separately from image keys. Check for extra unnamed controls and clipped content at narrow widths.
Check application areas outside the header after switching. Check for unexpected action feedback outside the named result.
The reference set has no dark or reversed capture. Compare those states with source behavior and record the missing images.

## Check the text edges and volume after each direction change

The [input alignment](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/input.rs#L671-L687) follows the global direction.
The [slider fill](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/slider.rs#L354-L377) starts at the same logical edge.
The desktop driver exposes painted rectangles and field bounds. It cannot read the edges of the letters.

### Measure the original image

Use the [Kit capture](../../../../design/explorer-review/reference/light/40-layout-direction.jpg) at original size. Count from zero and include both endpoint pixels.
Direction covers rows 203 through 268. Arabic Form covers rows 349 through 768.
The input columns run from 418 through 977. The right boundary is 978.
In rows 455 through 472, the greeting has dark pixels from x 429 through 498.
In rows 503 through 520, the magnifier covers x 430 through 441. The placeholder covers x 450 through 485.
These samples count gray values below 180 on a scale from 0 to 255.
At y 659 the visible dark fill runs from x 418 through 578. The thumb covers the end of the fill.
The underlying fill spans 168 pixels. The remaining track spans 392 pixels.

### Compare both delivery modes

1. Open Layout Direction in a fresh light window at 1141 × 1399. Leave volume at 30.
2. Capture the initial view. Compare the greeting, magnifier and placeholder with the measured ranges above.
3. Choose Switch to Right to Left. Measure from each field's current right boundary.
4. Expect the greeting's rightmost ink about 11 pixels inside the name field.
5. Expect the magnifier center about 18 pixels inside search. Expect the placeholder about 32 pixels inside search.
6. Verify that the placeholder sits left of the magnifier. Reject overlap, clipping or a second magnifier.
7. Enter كتاب in search. Confirm its right edge replaces the placeholder beside the magnifier.
8. Clear the name. Confirm الاسم الكامل aligns with the greeting's former right edge.
9. Restore مرحبا بالعالم. Choose Switch to Left to Right.
10. Confirm both values remain. Check the greeting near the left inset and كتاب just right of the magnifier.
11. Clear search. Compare both original text ranges again. Reject unchanged left alignment during the reversed state.
12. Repeat locally and through the in-process server. Record the text edges and slider positions for each capture.

Logical alignment predicts the reversed offsets. Only the initial image supplies measurements.
At each change, measure from the current track's left boundary.
In the initial and restored layouts the dark segment occupies the first 168 pixels. The thumb center is 168 pixels from the left.
In the reversed layout the dark segment occupies the last 168 pixels. The thumb center is 392 pixels from the left.
For the original track bounds these centers are x 586 and x 810.
Reject a second dark fill, a reversed value of 70, a stationary thumb or a gap between fill and thumb.
