# Marker visual checks

[Kit source index](../../research/01-source.md) · [Exact page and section descriptions in case 9](../../features/03-story.md#scenarios)

Compare the English detail in Local and signed Server modes. Read the sections below in order.
A row means one example, including its icon and any adjacent action.
Count 34 rows across ten sections. Reject extra rows, duplicate labels within a section, misplaced icons and missing actions.

## Measured light capture

[Original light image](../../../../design/explorer-review/reference/light/44-marker.jpg) measures 1141 × 1399 pixels.
Coordinates start at the upper left. Pixel ranges include both ends. Row centers are approximate.
The navigation ends at x=254. Marker starts near (271,60). Its description starts near (271,100).
The header rule sits at y=135. Panels span x=271–1124 with about 16 pixels on each outer side.
Examples span x=358–1037. This leaves about 87 pixels inside each side.
The bottom bar starts at y=1370. Do not use this crop as evidence for later rows.

| Section | Heading top | Description top | Panel top–bottom | Row centers from top |
| --- | ---: | ---: | --- | --- |
| Variants | 155 | 179 | 203–340 | 231, 268, 305 |
| Alignment | 384 | 407 | 432–672 | 460, 492, 537, 580, 614, 646 |
| Status | 717 | 739 | 764–917 | 792, 825, 858, 891 |
| With icon | 961 | 984 | 1009–1129 | 1037, 1070, 1103 |
| Loading styles | 1173 | 1196 | 1221–cropped | 1249, 1286, 1323, 1360 |

The Earlier messages lines span x=358–630 and x=765–1037 at y=267.
The Unread messages edge spans x=358–1037 at y=323.
The line before Today spans x=358–986 at y=645. There is no line after Today.
The Status outline measures 854 by 154 pixels. Its four icon slots span x=358–373.
Labels start at x=382. Each 21-pixel row follows a 12-pixel gap after the previous row.
The first row starts 17 pixels below the panel top. The last ends 17 pixels above the panel bottom.
Kit centers each 12-pixel extra-small spinner in a 16-pixel slot. The painted strokes occupy less space.

## Source rules for every section

A root font unit (rem) equals the root text size. Use these rules for all ten sections, including those outside the image.
Kit uses a vertical stack with a 1 rem gap and a 1.5 rem bottom margin on each outlined group.
Place the medium weight heading above its extra-small muted description with a 0.25 rem gap.
Center the content column inside a large-radius rounded outline. Limit the column to 42.5 rem.
Hide horizontal overflow. Shrink the column on narrow screens. Wrap long text without cutting letters or overlapping controls.
Rows use the full column width, at least 1 rem height, small muted text and 1.5 line height.
Align content at the start unless specified. Center each icon inside a fixed 1 rem square.
Allow 0.5 rem between row items. Use no row frame, icon, animation or action unless listed.
Reject full-width stretched columns, shifted centers, collapsed gaps, clipped labels, extra spinners and side borders.
Kit defines Default Light in `crates/component/src/theme/default-theme.json` and `default-colors.json`.
Use white behind the examples, muted #737373, border #e5e5e5, success #22c55e and danger #ef4444.
Use #171717 for primary and accent foreground, #f5f5f5 for accent background and #0a0a0a for the link.
Read the exact descriptions in case 9 above each group. Check the following rows from top to bottom.

### 1. [Variants](../../../../design/explorer-review/reference/light/44-marker.jpg)

Use 1 rem gaps. Plain status update starts at the left. Center Earlier messages between equal one-pixel border-colored lines.
Leave another 0.25 rem beside each line. Unread messages starts at the left with 0.5 rem bottom padding.
Draw only a one-pixel bottom edge in the border color.

### 2. [Alignment](../../../../design/explorer-review/reference/light/44-marker.jpg)

Use 0.75 rem gaps. Start with Leading by default.
Center Info and Messages are end-to-end encrypted together.
Center both lines of the next notice. The capture wraps before “around its center.”
“The answer was stopped before it finished. Edit the question or ask again, and a long notice wraps around its center.”
Center “The message could not be sent.” and the small text button Retry together.
Align Delivered and then Today to the same right edge. Only Today has a line before it. Reject a line after it.

### 3. [Status](../../../../design/explorer-review/reference/light/44-marker.jpg)

Use 0.75 rem gaps. Align the four icons and their label starts in two columns.
Use success green CircleCheck and Online, extra-small Spinner and Alice is typing…, then Bell and Unread notifications.
Use danger red Info and Message could not be delivered. Reject Retry here.

### 4. [With icon](../../../../design/explorer-review/reference/light/44-marker.jpg)

Use 0.75 rem gaps. Pair Info with Conversation details updated and Star with Pinned for your team.
No icon is required starts at the icon column. Reject an empty icon slot.

### 5. [Loading styles](../../../../design/explorer-review/reference/light/44-marker.jpg)

Use 1 rem gaps. Place one extra-small Spinner before shadcn/ui · Loading messages….
ChatGPT · Thinking uses a text highlight. Keep Info beside 正在探索 4 个文件… during its sweep.
Custom color, width, and direction uses a three-second reverse primary sweep with 45% half-width.
Below the crop, show Reusable shimmer without a Marker as standalone muted text.
Reject a spinner beside any shimmer. With reduced motion, keep Thinking readable and still.

## Below the image

The following links identify the crop boundary only. Use the Kit source and a live Kit window for these sections.
Do not infer their positions, motion or colors from the cropped image.

### 6. [Shimmer settings](../../../../design/explorer-review/reference/light/44-marker.jpg) — outside capture

Use 0.75 rem gaps. Default playback repeats left to right every two seconds with 30% half-width.
Change only one setting per row. Faster highlight sweep takes 900 milliseconds. Wider highlight band uses 55% half-width.
Right-to-left sweep reverses direction. Semantic primary highlight uses primary color.
Play the highlight once stops after one pass. Loading is disabled stays still throughout.

### 7. [Separator](../../../../design/explorer-review/reference/light/44-marker.jpg) — outside capture

Use a 1 rem gap. Center Today between equal lines as in Variants.
Center Star and Pinned messages together between two primary lines at 35% opacity.

### 8. [Border](../../../../design/explorer-review/reference/light/44-marker.jpg) — outside capture

Use a 0.75 rem gap. Pair Info with 3 unread messages above the default bottom edge.
New replies since your last visit has no icon. Its bottom edge uses primary color at 40% opacity.
Use the same padding and edge thickness as Variants.

### 9. [Links and buttons](../../../../design/explorer-review/reference/light/44-marker.jpg) — outside capture

Use a 0.75 rem gap. Info precedes Open the component documentation. Only this link requests https://gpui-kit.com/.
Place Star, A saved draft is ready and the small ghost button Open draft in one row.
Neither button in the gallery sends a link request. Do not simulate a delivery or draft transition.

### 10. [Custom style](../../../../design/explorer-review/reference/light/44-marker.jpg) — outside capture

Place Star before Pinned message on one rounded accent surface. Use the theme radius and accent foreground.
Inset both sides by 0.75 rem and both vertical edges by 0.5 rem. Reject a separate icon tile.

## Evidence limits

The image gives no dark comparison, lower section anchors, motion timing or action results.
Check font weight, glyph contours, per-line centering, icon rotation, highlight shape and exact theme colors in a live comparison.
Check narrow wrapping, horizontal clipping, button treatments, focus order and the standalone shimmer structure separately.
A simulated window cannot establish signed network delivery. Record signed host results separately.

## Executable observations

The Marker cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/marker/spec.rs`) use a 1141 by 3200 simulated window.
The extra height exposes lower rows. Compare relative positions there. Check absolute anchors in the original capture separately.
The driver uses proposed names under `marker-`. Kit supplies `marker-retry-send`, `marker-documentation-link` and `marker-open-draft`.
The driver reads icon file names and gradient rectangles. It cannot measure text highlights painted directly on glyphs.
Check clipped band widths, primary highlight color, gradient opacity and exact timing with frame captures.
Confirm all 34 rows manually to detect extra unnamed content. Check both Today labels in their own sections.


## Manual comparison in each mode

1. Open the English Marker detail in Kit and Explorer. Select Default Light and turn off Reduce Motion.
2. Match the reference scale and window size. Compare the first five sections before scrolling.
3. Compare each Status label and icon with the color table in [case 2](../../features/03-story.md#scenarios).
4. Inspect the foreground before blending. Use the theme values above. Compression and smoothing change edge pixels in the image.
5. Verify a green check inside a circle, rotating muted spinner, muted bell and red circled information symbol in order.
6. Reject swapped colors, tinted backgrounds, extra icons, stationary spinners or a second Retry.
7. Compare both wrapped lines against x=698. Narrow the window until the notice wraps again. Keep each line centered and readable.
8. Scroll below the fourth loading row. Confirm the standalone muted shimmer appears before Shimmer settings.
9. Record two full sweeps with frame times. Compare successive center crossings for 900, 2000 and 3000 milliseconds.
10. Check direction and half-width against sections 5 and 6. Compare the primary peak against the live Kit text.
11. Observe a second cycle. Only the repeating rows move. Enable Reduce Motion and reopen Marker. Thinking stays still.
12. Scroll through Separator and Border. Compare both pinned lines and the replies edge against their separate opacity rules.
13. Tab through the actions. Check Retry, the documentation link and Open draft in reading order.
14. Compare the last row with the live Kit accent fill and corner radius. Record any clipping or extra rows.
15. Save each observation with the mode, theme and window size. Repeat with the signed Server connection.
