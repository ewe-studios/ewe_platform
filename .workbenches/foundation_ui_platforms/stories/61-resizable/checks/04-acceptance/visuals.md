# Resizable visual checks

## Measured light image

[Original Kit image](../../../../design/explorer-review/reference/light/57-resizable.jpg) measures 1141 × 1399 pixels (px).
Coordinates start at its upper left. Text positions indicate approximate ink starts. Border coordinates include the last pixel.
The sidebar ends at x=254. The selected Resizable row spans approximately x=12–241 and y=492–519.
The white page starts at x=255. The bold dark title “Resizable” starts near (271,61).
The gray subtitle “The resizable panels.” starts near (271,100). A gray rule crosses the page at y=135.
The footer starts at y=1370. The pointer beside the selected row belongs to the capture.

## Source rules for all four sections

Use the [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs),
[section](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L444),
[toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L541-L578)
and [divider](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/resizable.rs#L54-L146).
Source sizes use logical pixels. Spacing names identify Kit style settings.

- Stack four full-width sections with gap_6 and bottom margin mb_6. Align headings and descriptions left.
- Use medium weight headings and smaller muted descriptions (text_xs) with gap_1. Keep pane labels in regular foreground text.
- Use the rounded outline and clip horizontal overflow. Center the full-width square frame inside it.
- Give each frame a one-pixel theme border. Use p_4 padding at the top and left of each pane.
- Use a one-pixel theme border line between panes. Draw no icon, arrow button or permanent grip there.
- Center a rounded muted foreground mark across the line on engagement. Its thickness is 3 pixels.
- Check length and opacity after each transition. Hover gives 20 and 35%, press gives 28 and 60%, drag gives 44 and 90%.
- Move away after release. The mark disappears. Check both divider directions.
- For sections three and four, align one joined row of small outline buttons right above the frame with gap_2.
- Use square inner corners, a single shared edge and rounded ends. Keep the button labels on one row at reference width.
- Reject extra or missing panes, icons, controls, descriptions or sections. Reject swapped rows, overlapping text, unequal frame widths and shifted edges.
- Keep the same structure in both themes. Compare the light image only in light mode.

## 1. Nested Panels

[Light image, first section](../../../../design/explorer-review/reference/light/57-resizable.jpg) · [source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L71-L110)

“Combines horizontal and vertical splits with constrained panel sizes.”

Measured heading and description start near (271,156) and (271,179). The white rounded box spans (271,203) to (1124,836).
The thin light gray frame spans (288,220) to (1107,819). Vertical lines at x=439 and 807 reach y=479. They meet the horizontal line at y=480.
Horizontal lines cross the frame at y=480 and 739. Dark text starts near x=305, 455 and 823 at y=244.
The second Center and Bottom start near x=305 at y=503 and 762.

Source height is 600. Split the available height equally above the initial 80-pixel bottom row.
Show “Left (120px .. 300px)” at width 150, “Center” in the remainder and “Right” at width 300.
At the captured width, wrap before “300px)”. A second “Center” and “Bottom (80px .. 150px)” each span the frame.
Reject a missing second Center or vertical lines through it. Clamp Left to 120–300.
Drag Bottom up by 100 to reach 180. Its printed 150 does not set a maximum.

## 2. Growing Panel

[Light image, second section](../../../../design/explorer-review/reference/light/57-resizable.jpg) · [source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L113-L134)

“A flexible panel absorbs the space left by a constrained neighbor.”

Measured heading and description start near (271,889) and (271,912). The rounded box spans (271,936) to (1124,1369).
The white frame spans (288,953) to (1107,1352). A light gray divider runs at x=489.
Dark labels start near (305,977) and (505,977). Both fit on one line.

Source height is 400. “Left 2” starts at width 200 and stops at 200 and 400.
“Right (Grow)” takes the remainder. Reject a gap or any change in the outer width during a drag.

## 3. Flex Behavior

[Light image ends before this section](../../../../design/explorer-review/reference/light/57-resizable.jpg) · [source only](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L149-L217)

“Compare fixed and growing panels while toggling visibility.”

Check “Hide Left” then “Use flex_none: ON” above a 200-pixel high frame.
“Left” starts at 200 (150–400). “Center” takes the remainder. “Right” starts at 280 (200–400).
Hide Left. Require “Show Left” and remove the first divider. Center gains 200 and Right remains at 280.
Restore Left. Switch to “Use flex_none: OFF” and hide Left again.
Center and Right each gain 100 when space permits. Reject an empty column or a second divider while hidden.
Show Left again. Check the original order and widths.

## 4. Programmatic Resize

[Light image ends before this section](../../../../design/explorer-review/reference/light/57-resizable.jpg) · [source only](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L224-L296)

“Panel sizes can be changed by actions as well as dragging.”

Read “Compact left → 100”, “Reset left → 200”, “Compact right → 80”, “Reset right → 200” in order.
The arrows belong to the text. Reject separate icons. Below them, use a 200-pixel high frame.
“Left” and “Right” start at width 200 around “Center (grow)”. Center absorbs the full change.
Repeat each command. Reject any second change or movement of the opposite pane.
Compact right → 80 leaves Right at the [measured minimum](../../research/01-source.md#right-pane-minimum) of 100 pixels. Center gains 100 pixels.

## Inspect the divider paint

The [pointer band](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/resizable/resize_handle.rs#L267-L345) spans nine logical pixels.
It includes four invisible pixels on each side of one painted pixel.
The opening case checks all nine initial bands and their nontransparent filled rectangles in both delivery modes.
It rejects missing, duplicate, thick, short and displaced lines and permanent filled grips.

1. Open Resizable in light mode at 1141 × 1399. Move the pointer to the page title.
2. Capture at one image pixel per logical pixel. Magnify without smoothing.
3. At y=350, inspect x=438–440 and x=806–808. Only the middle pixel of each group is gray.
4. At y=481, check both groups again. All six pixels are white.
5. At x=580, inspect y=479–481 and y=738–740. Only y=480 and y=739 are gray.
6. At y=1100, inspect x=488–490. Only x=489 is gray.
7. Trace each divider from end to end. Reject dots, icons, extra strokes, gaps or a visible pointer band.
8. Hover three pixels beside the first vertical divider at mid-height. Expect the centered vertical hover mark.
9. Move six pixels away. Expect only the line. Return to the line and press without moving.
10. Check the pressed mark. Drag right by 30 pixels and hold. Check the dragging mark at the new divider center.
11. Release and move to the title. Check that the line remains and the mark disappears.
12. Repeat on the lower horizontal divider. Move vertically and drag upward. Expect a horizontal mark.
13. Compare each settled mark with the lengths and opacity settings above. Use paint inspection for exact opacity.
14. Scroll to both lower sections. Repeat the idle inspection on each divider. Hide Left and verify its line disappears.
15. Repeat in dark mode and in both delivery modes. Record the theme, mode, scale, state and capture for each discrepancy.

The scan positions above come from the light image. The pointer distances and mark states come from source.
Filled rectangles cannot establish final contrast, clipping, overlaid artwork or the exact blending of an animated mark.

## Open visual evidence

The desktop tests compare named text, bounds, divider positions, toolbar alignment, state changes and selected obsolete controls.
Their tall viewport exposes all four sections. It cannot prove the original viewport crop or scrolling.
Inspect the sidebar, footer, page margins, absolute anchors, section gaps, outer outlines, font weights, wrapping and clipping separately.
Check colors, opacity, corners, shared edges, line thickness, pointer transitions and missing or extra artwork by eye.
Named bounds cannot exclude every extra unnamed pane, label, section or button.
No dark image, lower-section image or interaction image exists here. Keep each comparison open until Kit evidence exists.
