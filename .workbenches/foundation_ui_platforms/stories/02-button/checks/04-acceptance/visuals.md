# Button visual checks

## Measured image coordinates

All three original images measure 1141 × 1399 pixels. Measure from the upper left, including the window bar.
Coordinates give approximate inclusive pixel ranges. Text coordinates measure visible ink. Box coordinates measure the outer border.
The [light top](../../../../design/explorer-review/reference/light/10-button.jpg) and [dark top](../../../../design/explorer-review/reference/dark/10-button.jpg) share the same anchors.
The [light continuation](../../../../design/explorer-review/reference/light/10-button-page2.jpg) keeps the header and moves Dropdown up 961 pixels.
No dark continuation exists. Do not use an Explorer image to fill this gap.

The title Button starts at x272, y61–79. The smaller muted line at y99–114 reads “Displays a button or a component that looks like a button.”
The divider crosses y135. Size: Medium and Options form a right-aligned pair with text at x961–1046 and x1065–1114, y158–170.
Both have neutral faces and thin outlines. Only Shadow starts checked in Options.
Reject a row of exposed settings, a reset button, Save controls or status lines.

## Shared source rules for every section

See [section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L444) and [button sizing](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L740-L772).
Kit uses style units. The suffixes in `gap_4`, `gap_6` and `mb_6` name spacing steps, not image pixels.
Use medium-weight titles and extra-small muted descriptions with `gap_1`. Use `gap_6` between sections and `mb_6` below each box.
Center content on both axes. Use `gap_4` between examples. Wrap whole examples and hide horizontal overflow.
Variants, Outline and Dropdown use `w_128`. Medium and Large use `h_8` with different padding. Small uses `h_6`. XSmall uses `h_5`.
Compact reduces Medium label padding from `px_2p5` to `px_2`. Keep Press me unchanged.
Use normal foreground on neutral surfaces. Reverse the light and dark foreground contrast with the theme.
Each section starts at x271. Each rounded, thin outlined box spans x271–1124 with a 16-pixel right margin.
Center each row near x698. At this capture size, normal faces measure 32 pixels high with about 16 pixels above and below.
Normal rows have 16-pixel gaps. Joined segments share edges. Each item centers its smaller label and symbols vertically.
Start enabled, idle and unselected. Disabled blocks actions. Selected preserves labels. Loading blocks repeated input on affected examples.

## Section anchors and contents

Apply the shared rules to each row. The first number gives the heading top. The range gives the box edges on the vertical axis.
Quoted descriptions sit immediately below their headings. Omit descriptions where none appear below.
The slash separates rows in a box. Compare all items in order.

| Section and capture | Heading and box | Content and exceptions |
| --- | --- | --- |
| [Pressed style](../../../../design/explorer-review/reference/light/10-button.jpg) | 203, 232–297 | Center one neutral Press me at x657–738. Remove its small shadow only during hold. Restore it on release. |
| [Variants](../../../../design/explorer-review/reference/light/10-button.jpg) | 349, 397–510 | “Visual treatments communicate action priority.” Default, Primary, Secondary, Danger, Warning / Success, Info, Ghost, Link, Text. Start at x480, y414. Use neutral outline, contrasting solid, gray, red, amber, green and blue. Keep Ghost quiet, underline Link and leave Text plain. |
| [Icons](../../../../design/explorer-review/reference/light/10-button.jpg) | 563, 610–675 | “Icons can lead labels or appear in custom content.” One row starts at x307. Outline Check Confirm, Close Abort and four-corner Maximize. Follow Custom Child with ChevronDown and Eye at x752 and x771. Use Check before ghost Confirm, underlined Link and plain Text Button. |
| [Progress](../../../../design/explorer-review/reference/light/10-button.jpg) | 728, 775–840 | “Buttons can show determinate progress.” Four Installing... faces span x443–952 at y792–823. Use leading rings at 25%, 35%, 68% and 85%. Contrast the first ring against solid Primary. Outline the other three. No click action. |
| [Outline](../../../../design/explorer-review/reference/light/10-button.jpg) | 892, 940–1088 | “Outlined treatments keep actions visually quiet.” Primary Button, Normal Button, Danger Button / Warning Button, Success Button, Info Button, Ghost Button / Link Button, Text Button. Rows start at y957, 1005 and 1053. Use contrasting, neutral, red, amber, green and blue outlines. Keep the last three quiet. Underline Link Button. |
| [Dropdown](../../../../design/explorer-review/reference/light/10-button.jpg) and [continuation](../../../../design/explorer-review/reference/light/10-button-page2.jpg) | 1141, 1188–1301 or 180, 227–340 | “A caret indicates an attached menu.” Primary Button, Default Button, Secondary Button / Ghost Button, Link Button, Small Button. First face spans x461–601. Use contrasting solid, neutral outline, gray, ghost, underlined and outlined faces. Each trailing caret stays after activation. No menu opens. |
| [Horizontal group](../../../../design/explorer-review/reference/light/10-button-page2.jpg) | 392, 421–486 | One, Two, Three. Join three neutral outlined segments left to right at x620–775. Center labels at y453. Loading leaves them usable. |
| [Vertical group](../../../../design/explorer-review/reference/light/10-button-page2.jpg) | 538, 567–696 | One, Two, Three. Join three equal-width neutral segments at x668–727. Center labels near y600, 632 and 664. Loading leaves them usable. |
| [Selection group](../../../../design/explorer-review/reference/light/10-button-page2.jpg) | 748, 796–861 | “Groups support single or multiple selection.” Join compact outlined Disabled, Loading, Selected and Compact at x551–844. No initial selection. Single choice replaces the prior choice. Multiple selection preserves other choices. |
| [Icon-only](../../../../design/explorer-review/reference/light/10-button-page2.jpg) | 914, 961–1026 | “Compact actions can omit visible labels.” Six squares at y978–1009. Centers near x578, 626, 674, 722, 770 and 818. Show primary Search, neutral Info, red Close, primary Search, outline Search and ghost ArrowLeft. Loading replaces the first and last symbols with LoaderCircle. |
| [Custom size](../../../../design/explorer-review/reference/light/10-button-page2.jpg) | 1079, 1126–1183 | “A fixed pixel size is available for compact icon actions.” Center one outline Heart at x690–705, y1149–1161. Its ghost target measures 24 × 24 source pixels at every size. |
| [Custom color](../../../../design/explorer-review/reference/light/10-button-page2.jpg) | 1236, 1264–1329 | Custom Button, Outline Button and Icon Button span x505–621, 638–752 and 769–889 at y1281–1312. Use theme magenta and outline the last two. Put Bell before Icon Button. Source hover and active colors use 10% and 20% magenta opacity. |

## Rejection and manual evidence

Reject any extra, missing, reordered or clipped item. Reject shifted groups, wrong row breaks at the reference size and detached icons.
Reject a fixed Small Button, a resized Heart target, changed Press me padding, visible icon-only captions or a caret that opens a menu.
At narrow widths, check wrapping and scroll to the last complete face. Keep the header fixed.
Check both modes against the images. Record the viewport, theme, section, expected bounds and observed difference.
The desktop checks cannot read shadow layers, font weight, glyph rasterization, exact border radius or the final blended colors.
Check these visually, including shadow removal and restoration, caret opacity, loading motion and custom hover and press colors.
Check menu divider placement, section clipping and narrow wrapping visually. Record lower dark sections as missing reference evidence.

## Theme color values

The [default Kit theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json) maps magenta to purple-600 in light mode and purple-400 in dark mode.
The [palette](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json#L1877-L1900) gives foreground values `#9333ea` and `#c084fc` respectively.
These are source values. The image compression changes individual pixel colors.

## Custom color pointer comparison

The [light continuation](../../../../design/explorer-review/reference/light/10-button-page2.jpg) shows the resting row.
The full rectangular spans exclude the rounded corner cutouts. Measure widths through y1297.
In screenshot pixels the faces measure 117 × 32, 115 × 32 and 121 × 32.
Both horizontal gaps measure 16 pixels. The first and last faces leave 234 pixels at each side of the frame.
The frame spans x271–1124, y1264–1329. Its top and bottom edges each sit 17 pixels from the face edges.
The image shows one instant. Use the [story colors](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L91-L95) and [component states](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L1096-L1492) for the transitions.

Each table entry gives the source opacity of theme magenta before the renderer combines it with the surface.
The driver compares each painted channel within one level on a scale from 0 to 255.
Do not compare these source values directly with compressed screenshot pixels.

| State | Outside | Enter | Hold | Release inside | Exit |
| --- | --- | --- | --- | --- | --- |
| Ready, all three | 20% | 10% | 20% | 10% | 20% |
| Disabled, Custom Button | 15% | 15% | 15% | 15% | 15% |
| Disabled, Outline Button and Icon Button | 10% | 10% | 10% | 10% | 10% |
| Loading, all three | 20% | 20% | 20% | 20% | 20% |

### Manual comparison of the final painted result

1. Open Button in Local mode. Choose Medium. Leave only Shadow checked in Options.
2. Scroll to Custom color. Align the frame with the light continuation at the same capture size.
3. Place the pointer eight pixels above the center of the top edge of Custom Button.
4. Capture the resting face. Move to its center and capture the lighter hover fill.
5. Hold the primary pointer button. Capture the stronger fill without moving the pointer.
6. Release inside. Check that the lighter fill returns before you move outside.
7. Move back to the initial point. Check that the resting fill returns.
8. Repeat on Outline Button and Icon Button. Check the thin outlines and the Bell before Icon Button.
9. Enable Disabled alone with Shadow. Repeat steps 3–8. Check muted labels, dim outlines and unchanged fills during pointer movement.
10. Clear Disabled. Enable Loading. Repeat steps 3–8. Check the normal resting colors throughout.
11. Check that each spinner moves before its label. On Icon Button the spinner replaces Bell.
12. Clear Loading. Check that Bell returns and each face responds to pointer entry again.
13. Repeat in dark mode and in signed Server mode. Record the theme and delivery mode with each capture.

Reject a missing hover fill, a persistent pressed fill after release, moving labels during pointer entry or an action while unavailable.
Check final compositing, outline continuity, spinner motion and icon replacement by eye. The driver reads solid face fills and indicator bounds.
The dark continuation remains unavailable. Compare dark transitions against the running Kit example and record the missing still image.

## Icon-only proportions and states

Use the [original light continuation](../../../../design/explorer-review/reference/light/10-button-page2.jpg) at 1141 × 1399.
The measured frame spans y961–1026. The six Medium targets span y978–1009.
The visible primary squares span x562–593 and x706–737. Both measure 32 × 32 pixels.
The centers are 48 pixels apart. The source establishes the invisible ghost target and the other sizes.
Do not measure a target from the colored part of its symbol.

| Position | Medium target x range | Symbol and treatment | Loading |
| --- | --- | --- | --- |
| 1 | 562–593 | Search on primary | LoaderCircle |
| 2 | 610–641 | Info on the neutral default face | Loader |
| 3 | 658–689 | Close on danger | Loader |
| 4 | 706–737 | Search on primary, same dimensions as position 1 | Loader |
| 5 | 754–785 | Search on the neutral outlined face | Loader |
| 6 | 802–833 | ArrowLeft on ghost, no fill or border | LoaderCircle |

The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L662-L719) sets Loading last on Info.
This replaces the earlier true value. The fourth identifier contains “small” but has no size override.
Each control has the Button role. All six start enabled. The story attaches no click handler.
Keep accessible names separate from visible text. Reject visible captions, duplicate symbols and an idle spinner.

| Toolbar size | Square side in source pixels | Centered symbol side in source pixels |
| --- | --- | --- |
| XSmall | 20 | 12 |
| Small | 24 | 14 |
| Medium | 32 | 16 |
| Large | 32 | 24 |

Use [button sizes](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L741-L749) and [icon sizes](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/icon.rs#L263-L270).
At Medium, the symbol box leaves 8 pixels on every side. The stroke measures 1⅓ pixels.
Each Kit asset uses a 24 × 24 coordinate system. The paths have no fill. Strokes have round ends and joins.
Read the source paths in `crates/assets/assets/icons/` in the Kit checkout. The coordinates below measure stroke centers before rasterization. Add one source unit on each side for the stroke.

- Search (`search.svg`) has center (11,11), radius 8 and a handle from (16.66,16.66) to (21,21).
- Info (`info.svg`) has center (12,12) and radius 10. Place the dot at (12,8) and the stem at x12 from y12 to y16.
- Close (`close.svg`) joins opposite corners of the square from (6,6) to (18,18).
- ArrowLeft (`arrow-left.svg`) runs from (19,12) to (5,12). Its arms end at (12,5) and (12,19).

### Theme treatment

These [theme values](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/schema.rs#L803-L838) describe colors before blending. The [danger rule](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/schema.rs#L953-L957) uses 20% opacity for the fill.

| Positions | Light stroke and fill | Dark stroke and fill | Border |
| --- | --- | --- | --- |
| 1, 4 | #fafafa on #171717 | #171717 on #fafafa | None |
| 2, 5 | #0a0a0a on white | #fafafa on #2f2f2f at 30% | One pixel, #e5e5e5 light or #2f2f2f dark |
| 3 | #ef4444 on 20% #ef4444 | #f87171 on 20% #f87171 | None |
| 6 | #171717 on transparent | #fafafa on transparent | None |

### Manual inspection

1. In Local mode, open Button at Medium. Clear Disabled, Loading, Selected and Compact.
2. Scroll to Icon-only. Compare each position with the light continuation at its original scale.
3. Magnify the row. Check round ends, smooth circles, the separate Info dot and the two crossing Close strokes.
4. Compare the two primary squares. Reject a smaller fourth square or a different magnifier.
5. Select each toolbar size. Compare all six squares and centered symbols with the source dimensions.
6. Return to Medium. Enable Loading. Verify that each symbol disappears and a rotating indicator replaces it.
7. Check one open circular arc at positions 1 and 6. Check eight radial strokes at positions 2–5.
8. Clear Loading. Check that every original symbol returns and all indicators disappear.
9. Repeat in signed Server mode and both themes. Record each mismatch by position, size, theme and delivery mode.

The [spinner source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/spinner.rs#L18-L81) gives one rotation in 800 milliseconds.
Check smooth rotation over a full turn. The driver samples motion and path endpoints. It cannot inspect antialiasing, stroke caps or final blended pixels.
