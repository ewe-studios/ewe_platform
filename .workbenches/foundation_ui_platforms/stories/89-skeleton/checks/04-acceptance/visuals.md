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
Solid interiors sample near #f7f7f7. Shapes have no stroke, text or icon.

## Text

[Kit Text](../../../../design/explorer-review/reference/light/67-skeleton.jpg) comes first.
“Text” starts near (271, 156). “Represents an avatar and text while profile content loads.” starts near (271, 179).
The frame measures (271, 203, 854, 82). The centered row leaves 247 pixels on each side.
The circle measures (518, 220, 48, 48). Its center aligns vertically with the pair of bars.
After 12 pixels, the rounded bars measure (578, 224, 300, 16) and (578, 248, 200, 16).
Their left edges align. The gap measures 8 pixels. Reject a square avatar, equal bars or an offset second line.

## Card

[Kit Card](../../../../design/explorer-review/reference/light/67-skeleton.jpg) follows Text.
“Card” starts near (271, 337). “Combines media and text placeholders in a content card.” starts near (271, 360).
The frame measures (271, 384, 854, 262). The centered stack leaves 327 pixels on each side.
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

## Manual checks in each delivery mode

Compare the exact font, weight, glyph positions, text colors, frame outline, corner curves and absolute page offsets against the image.
Check for additional headings, icons, images, text, controls and paint outside the measured groups.
Check clipping, keyboard traversal, accessibility names and the action log. Verify zero placeholder actions.
Inspect smooth easing and repeat timing between sampled frames. A still image cannot verify these behaviors.
