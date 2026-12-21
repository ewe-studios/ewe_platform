# Icon visual comparison

Use the [original light Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg).
The image measures 1141 × 1399 pixels. Coordinates start at the upper left.
Ranges include both ends. Ink means the visible part of a letter or symbol.
The measurements below describe this image only. Allow one pixel for rounding when comparing edges at this size.

## Page and shared section rules

The sidebar ends at x 254. The content starts at x 271 and ends at x 1124.
The bold black title “Icon” has ink at y 62–78.
The gray line “SVG Icons based on Lucide.dev” has ink at y 100–111.
Scalable Vector Graphics (SVG) describes the drawing format.
A horizontal rule at y 135 separates the page title from the examples.

Each section uses the following layout. Each heading and description starts at x 271.
The white frame extends from x 271 to 1124, with center x 698 and 16 pixels of space on each side.
Each frame has one thin light gray rounded outline and about 16 pixels of inner space.
Each frame uses 16 pixels of padding inside a one pixel border.
Keep the six examples in the order below. Keep each row on one line at this width.
Reject a missing, repeated, extra, clipped, overlapping or shifted item. Reject unequal outside margins or a frame around the heading.
At smaller widths, keep source order when the row wraps. Scroll vertically to inspect all examples.
Reject horizontal spill and inaccessible content.

### Source rules for all six sections

See [StorySection](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445)
and [IconStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs).
Kit uses medium weight muted headings and extra small muted descriptions with a gap of 4 at the default font size.
It centers the content in both directions. It allows wrapping and hides horizontal overflow.
The section margin and column gap each use 24 at the default size. The inner row gap uses 16.
The first two inner groups use 30 times the root font size. The other four use 480 pixels.
These widths apply to the content inside each frame.
The light theme uses muted gray #737373, border #e5e5e5 and group foreground #171717.
The colors and sizes here come from Kit styles. The compressed image can change edge colors.

## 1. SVG bytes

[Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg) · Heading ink y 156–170, description y 179–189, frame y 203–303.

“Embedded icons share the same sizing, colors, and loading behavior.”

Read the first line from left to right at y 236.
Small search ink spans x 511–522 and y 230–241. Large search ink spans x 542–561 and y 226–245.
The Search button lens and handle span x 592–605 and y 229–242.
These ink bounds count grayscale values below 180 on the 0 to 255 scale. They include the handle.
The source uses 14 and 24 pixel boxes at the default size. The first inherits group foreground #171717. The second uses primary #171717.
Keep the same circular lens and lower right handle. Reject a diamond or a reversed handle.
Three outlined buttons follow at y 220–251 with about 16 pixels between them.
Search spans approximately x 580–670. Its lens comes before the label.
Searching spans approximately x 687–797. Its muted open circle replaces the lens and rotates.
Actions spans approximately x 814–884. It has no leading symbol.
Below the row, small muted text starts at x 510. Its ink spans y 270–283.
Read “Choose a button or menu item to try the icon slots.”
Kit uses a 12 pixel gap between the row and message at the default size.
Reject Replace glyph, Reset, a second result or any change after pressing Searching.

The still shows the initial state only. Search sets “Search selected from the button.”
Actions opens one Search item with a leading lens. Escape keeps the last report.
Clicking Search in the menu or pressing Enter on it closes the menu and sets “Search selected from the menu.”
Keep the report below the row. No open menu image establishes its exact bounds.

### Inspect lens curvature in both delivery modes

1. Open Icon in English with the light theme at 1141 × 1399. Capture the initial row at native scale.
2. Compare each of the three ink boxes above with the [Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg).
3. Enlarge both captures eight times with nearest neighbor sampling. This keeps the original pixels visible.
4. Trace the outer and inner edges through all four quadrants. Look for one smooth closed ring with a clear center.
5. Reject flat chords, pointed corners, breaks, filled centers, extra strokes and doubled outlines.
6. Check the single diagonal handle. It joins the lower right rim and ends with a rounded tip.
7. Open Actions. Compare the Search item with the same Kit drawing in `crates/assets/assets/icons/search.svg`.
8. Repeat the edge and handle checks for the menu item. Record both captures, the mode and each discrepancy.

The drawing uses a 24 by 24 coordinate system. Its unfilled circle has center (11, 11), radius 8 and stroke width 2.
The handle runs between (16.66, 16.66) and (21, 21). Scale these coordinates with the icon box.
The automated check requires one complete turn without reversals, repeated adjacent endpoints or skipped quadrants.
The desktop reports the same endpoints for straight lines and curves. It also omits pen lifts and closure commands.
A diamond can share all four endpoints with a curved circle. Keep the pixel comparison open until the rendered edges pass.

## 2. Cloning and views

[Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg) · Heading ink y 356–370, description y 379–389, frame y 403–462.

“Both arrows retain their SVG bytes and 90° rotation.”

The single dark regular text row centers at y 433. Clone spans x 609–649, then arrow ink spans x 670–685.
Entity spans x 707–746, then arrow ink spans x 768–783.
Kit uses two large 24 pixel boxes and 16 pixel gaps within and between pairs.
Both copies turn the same upward arrow 90 degrees clockwise. Reject different lengths, directions, weights or baselines.

## 3. Icons

[Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg) · Heading ink y 515–526, description y 538–548, frame y 562–613.

“Common interface symbols from the bundled icon set.”

Kit uses large text sizing. Seven dark symbols center at y 588 with a 34 pixel step.
The center positions are 596, 630, 664, 698, 732, 766 and 800.
Read circled Info, folded Map, Bot, GitHub mark, Calendar, Globe with meridians and outline Heart.
Keep the filled GitHub mark between Bot and Calendar. Reject text labels, substitutes and an eighth symbol.

## 4. Color

[Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg) · Heading ink y 666–677, description y 689–699, frame y 713–770.

“Icons inherit semantic foreground colors.”

Maximize has four outward corners at center (678, 742). Minimize has four inward corners at (718, 742).
Their ink spans x 668–687 and 708–727. Kit uses equal 24 pixel boxes with a 16 pixel gap.
Keep green #16a34a first and red #dc2626 second. Reject swapped colors, unequal scales and labels.

## 5. Icon Buttons

[Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg) · Heading ink y 823–834, description y 846–856, frame y 870–935.

“Icons can be used as compact button content.”

Three ghost buttons have no resting fill, text or visible button outline.
Each occupies about 32 pixels square with 16 pixels between buttons.
The ink spans y 896–909. Its centers are x 650, 698 and 746.
Read gray #737373 outline Heart, red #dc2626 crossed HeartOff and green #16a34a outline Heart.
Kit requests size 6 on the icons. Compare the visible 14 pixel ink inside each compact button.
Reject a filled heart, a missing slash or a changed report, color or shape after activation.

## 6. Custom Size

[Kit image](../../../../design/explorer-review/reference/light/34-icon.jpg) · Heading ink y 987–999, description y 1011–1021, frame y 1035–1088.

“Explicit dimensions support dense controls and counters.”

Center one small outlined square at (698, 1062). It spans x 688–707 and y 1052–1071.
The small dark label “10” has ink at x 691–703 and y 1057–1066.
Kit uses size 5 with zero horizontal padding. Reject a glyph, a second border, a wide pill or an increment after activation.
Keep the previous report.

## Evidence still required

Inspect font family, weight, line height, ink edges, corner radii, border tint and stroke widths in a matching capture.
Check actual glyph pixels, including lens curvature, the loader arc, corner directions, heart outlines and the slash.
A source name cannot prove asset contents. Drawing endpoints cannot prove curve control points or painted color.
Check for unregistered extra elements, clipped text, hidden overflow and incorrect wrapping at narrower widths.
Check motion continuity and direction across several frames. Review the open menu placement separately.
No dark capture or interaction sequence accompanies the light image.
