# Skeleton visual comparison

Use the [original light image](../../../../design/explorer-review/reference/light/67-skeleton.jpg) at 1141 × 1399 pixels.
Measure from the top left. Each rectangle gives left, top, width and height in image pixels.
Allow one pixel for compressed edges. The image shows one pulse phase. No dark image accompanies it.

## Page

[Kit page](../../../../design/explorer-review/reference/light/67-skeleton.jpg) starts at x 255 below the top strip.
The bold black “Skeleton” starts near (271, 61). The smaller gray line starts near (271, 100).
It reads “Use to show a placeholder while content is loading.”
A fine gray divider crosses the white pane at y 135.
Both sections use 16-pixel side margins and center their contents on x 698.
Each section has a medium gray heading above a smaller muted description.
The white frames have a thin light gray rounded outline and 16 pixels of inner vertical space inside the border.
All six measured interiors read #f7f7f7 at this pulse phase. Shapes have no stroke, text or icon.

## Text

[Kit Text](../../../../design/explorer-review/reference/light/67-skeleton.jpg) comes first.
“Text” starts near (271, 156). “Represents an avatar and text while profile content loads.” starts near (271, 179).
The frame measures (271, 203, 854, 82). The frame covers rows 203 through 284 inclusive. The centered row leaves 247 pixels on each side.
The circle measures (518, 220, 48, 48). Its center aligns vertically with the pair of bars.
After 12 pixels, the rounded bars measure (578, 224, 300, 16) and (578, 248, 200, 16).
Their left edges align. The gap measures 8 pixels. Reject a square avatar, equal bars or an offset second line.

## Card

[Kit Card](../../../../design/explorer-review/reference/light/67-skeleton.jpg) follows Text.
“Card” starts near (271, 337). “Combines media and text placeholders in a content card.” starts near (271, 360).
The frame measures (271, 384, 854, 262). The frame covers rows 384 through 645 inclusive. The centered stack leaves 327 pixels on each side.
The rounded media block measures (598, 401, 200, 180).
The rounded bars measure (598, 589, 200, 16) and (598, 613, 200, 16).
All three left and right edges align. Both gaps measure 8 pixels.
Reject a 360-pixel media block, a shorter last bar, a shifted stack or a profile.

## Source dimensions and behavior

[Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs) sets both inner section bases to 360 logical pixels.
The outer column centers them with `gap_6`. The [section wrapper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) adds `mb_6`, medium headings, muted extra-small descriptions and horizontal clipping.
Text uses `size_12`, a full radius, `gap_3`, then a flexible column with full and two-thirds widths.
Card uses a separate stack. Its full widths resolve against that stack. The media height is 180 and the last width is 200.
All bars use `h_4`. Vertical shape gaps use `gap_2`. Rectangles use the theme radius.
The [pulse](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/skeleton.rs) scales opacity from full to half and back every two seconds.
Reject any movement, clipping of a visible shape, overlap, focus on a placeholder or action after a click.
At narrow widths keep each group inside its frame. Reject missing, duplicate or extra sections, shapes, controls, icons or labels in either example.

## Fill and contrast

The [light theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json#L73) sets `skeleton.background` to #f5f5f5.
Each red, green and blue channel starts at 245. The white surface has 255 in each channel.
At half opacity the resulting channels reach 250. Only opacity changes during the pulse.
The driver checks the solid fills, padding and calculated blend. It cannot read final display pixels.

| Kit image region | Measured sample points (x, y) | Color |
| --- | --- | --- |
| Text and Card padding | (300, 244), (300, 491) | #ffffff |
| Circle and Text bars | (542, 244), (700, 232), (700, 256) | #f7f7f7 |
| Media and Card bars | (698, 491), (698, 597), (698, 621) | #f7f7f7 |

## Manual checks in each delivery mode

1. Open Skeleton in English with the light theme and motion enabled. Repeat in Local and signed Server modes.
2. Set the window to 1141 × 1399 pixels. Scroll to the top and capture at native scale.
3. Align the capture with the Kit image. Compare the header, six text runs, frame edges and corners at the listed anchors.
4. Check the bold title, medium headings and smaller muted descriptions. Reject extra labels, imagery, icons, controls or clipped edges.
5. Record four seconds of motion. Sample all eight points above with a color picker on the captured frames.
6. Verify white padding throughout. Expect equal color channels from 245 to 250 inside each shape across the pulse.
7. Reject a tint, a white disappearing shape or a fixed gray fill. The captured phase alone reads 247.
8. Check two smooth cycles with no jumps or movement. Compare the first, second and fourth seconds with the starting frame.
9. Reduce the detail width below 360 pixels. Confirm the bars shrink inside Text and Card stays below it.
10. Traverse forward and backward with Tab and Shift+Tab. Inspect the accessibility tree. No placeholder receives focus or an action name.
11. Clear the action log. Click each shape once. Expect zero placeholder actions, no links and no loaded profile.
12. Record unavailable observations as open. Attach the captures, sampled values and action log to the result.
