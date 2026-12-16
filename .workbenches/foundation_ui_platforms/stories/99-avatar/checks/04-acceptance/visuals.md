# Avatar visual comparison

## Reference and units

Use the [original light capture](../../../../design/explorer-review/reference/light/06-avatar.jpg) at 1141 × 1399 pixels.
Coordinates below are approximate screenshot pixels from the top left. Each rectangle gives left, top, width and height.
Compare relative alignment at other window sizes. Do not scale the portrait diameters with the window.
The capture shows English, Medium and a closed menu. It gives no evidence for dark colors or open menus.

### Shared layout from Kit source

[StorySection](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L391-L445) puts a medium-weight heading above extra-small muted text.
It uses gap_1 between lines, mb_6 below each section and the large theme corner radius.
The [story](../../research/01-source.md) uses gap_3 between sections.
Center the contents inside each outlined frame. Hide horizontal overflow. Wrap the horizontal rows when necessary.
Image, Fallback and Group use w_128 inside the frame. The custom sections use the full available width.
At the reference scale, gap_4 gives 16 logical pixels and gap_5 gives 20.
All five frames have white interiors, thin light gray outlines and rounded corners.
All headings and descriptions start near x 271. Frames end near x 1125. Both outer margins measure about 16 pixels.
Descriptions start about 23 pixels below headings. Leave about 38 pixels from each frame bottom to the next heading.
Reject missing, duplicated, reversed or clipped examples, misplaced descriptions and any extra controls in these frames.

## Page and toolbar

[Light reference](../../../../design/explorer-review/reference/light/06-avatar.jpg) · The selected Avatar row has a light gray background in the left rail.
The divider sits at x 254. The bold black title “Avatar” starts near (271, 61).
The muted line at (271, 100) reads “Represent a person or organization with an image or fallback.”
A horizontal divider at y 135 separates this header from the white toolbar.
The small outlined button at (1020, 152, 105, 24) reads “Size: Medium” in dark text.
Align its right edge with the frames. Do not add a zoom button or preview actions.
The [toolbar source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L610) lists XSmall, Small, Medium and Large.
Check only the active item. Close the menu after selection. Update the label and every adjustable diameter to 16, 24, 48 or 80 logical pixels respectively.
Reject multiple checks, stale labels, reordered choices or changes to either custom size.

## Image

[Light reference](../../../../design/explorer-review/reference/light/06-avatar.jpg) · Heading “Image” at y 192.
“Use an image when one is available.” at y 215.
Frame (271, 239, 854, 83). Center two 48-pixel circles at (666, 280) and (730, 280).
Leave 16 pixels between them and about 17 above and below.
Show Jason Lee (5518) in color before the unnamed black drawing on white (28998859).
Keep the thin neutral outlines. Reject initials over a portrait, repeated images or a square crop.

## Fallback

[Light reference](../../../../design/explorer-review/reference/light/06-avatar.jpg) · Heading “Fallback” at y 361.
“Show initials or an icon when no image is available.” at y 384.
Frame (271, 408, 854, 83). Center three 48-pixel circles at x 634, 698 and 762 on y 449.
Use the same gaps and padding as Image. Center small purple “JL” on pale lavender with a tinted edge.
Follow with the white User outline and white Building2 outline on light gray with neutral edges.
The source fits each icon in 60 percent of the diameter.
Kit uses two-unit strokes on a 24-unit square in `crates/assets/assets/icons/user.svg` and `building-2.svg`.
Keep round caps and joins. Check the head and shoulders, then windows and doorway.
Reject portraits, swapped symbols, substitute letters, off-center marks and strokes outside a circle.

## Group

[Light reference](../../../../design/explorer-review/reference/light/06-avatar.jpg) · Heading “Group” at y 530.
“Groups can limit visible avatars and show overflow.” at y 553.
Frame (271, 577, 854, 150). Center both rows on x 698. Their centers sit near y 618 and 686.
Leave about 17 pixels above and below. The source leaves 20 logical pixels between rows.
Show the first three of six above the first five of eleven.
Use 5518, 28998859 and 20092316 in both rows. Append yellow 22312482 and blue 150917089 below.
Use circular photos with thin neutral edges. Each earlier portrait covers 30 percent of the next diameter.
At Medium the center step is 33.6 logical pixels. Upper centers start near x 664 and lower centers near x 604.
After a four-pixel gap, center a separate pale mint circle near x 792. Center the muted “⋯” inside.
Reject initials, counts, a toggle, upper overflow, a sixth lower photo, reversed stacking and touching dots.

## Custom shape

[Light reference](../../../../design/explorer-review/reference/light/06-avatar.jpg) · Heading “Custom shape” at y 767.
“Set an explicit size and corner radius.” at y 790.
Frame (271, 814, 854, 134). Center portrait 5518 at (698, 881) with about 17 pixels above and below.
The source sets a 100-pixel square and four 20-pixel corners. Keep the default one-pixel neutral edge.
Reject a circular image inside a square frame, extra text, symbols, a heavy border or size changes.

## Custom style

[Light reference](../../../../design/explorer-review/reference/light/06-avatar.jpg) · Heading “Custom style” at y 988.
“Add borders and shadows to the image.” at y 1011.
Frame (271, 1035, 854, 134). Center portrait 20092316 at (698, 1102) with the same padding as Custom shape.
The source sets a 100-pixel circle, a three-pixel foreground border and a small shadow.
Check the near-black continuous edge and faint shadow below it. Reject a rounded square, extra text, symbols or a missing shadow.

## Capture checks that remain manual

Compare both delivery modes with the linked image. Record the viewport, theme, menu state and differences per section.
Inspect rail selection, header divider, font metrics, weights, foreground colors, fills and contrast.
Measure frame edges, padding, corner curves, text margins and the toolbar inset.
Check actual photo clipping, icon stroke widths and curves, shadow softness and the visible menu check mark.
Inspect wrapping, scroll access, clipping and unnamed extra content. Named bounds alone cannot prove these details.

## First settled frame

Use [the original light Avatar capture](../../../../design/explorer-review/reference/light/06-avatar.jpg).
Start each delivery mode in a fresh process with the light theme at Medium.
Set the viewport to 1141 by 1399 before opening Avatar. Record the first opening continuously.
Keep the pointer outside the detail area. Do not scroll, hover, resize, change themes or reopen Avatar.
Inspect the first stable view after image loading. Keep the recording and the first stable frame together.
Reject a persistent loading surface. Reject a portrait that first appears after additional input.
If the image load never settles, record that failure and keep the check open.

Compare these regions on the original and actual images. Use the same scale.
The table gives horizontal center, vertical center and mean red, green and blue channel levels on the original.
Each sample extends eight pixels left and right and thirteen pixels up and down from its center.
Include both ends. Each patch measures 17 by 27 pixels. The means omit the fractional part.
These samples locate the expected details. They do not substitute for a visual comparison of the complete crop.

| Position | Kit portrait | Center | Mean red, green, blue |
| --- | --- | --- | --- |
| Image left | 5518 | 666, 280 | 74, 55, 44 |
| Image right | 28998859 | 730, 280 | 180, 180, 180 |
| Upper first | 5518 | 664, 618 | 74, 55, 44 |
| Upper second | 28998859 | 698, 618 | 180, 180, 180 |
| Upper third | 20092316 | 732, 618 | 138, 113, 106 |
| Lower first | 5518 | 604, 686 | 74, 55, 44 |
| Lower second | 28998859 | 638, 686 | 180, 180, 180 |
| Lower third | 20092316 | 671, 686 | 141, 116, 108 |
| Lower fourth | 22312482 | 705, 686 | 207, 169, 48 |
| Lower fifth | 150917089 | 738, 686 | 127, 131, 130 |
| Custom shape | 5518 | 698, 881 | 65, 45, 36 |
| Custom style | 20092316 | 698, 1102 | 149, 123, 123 |

Check the face, drawing, hair, yellow artwork and blue artwork in order.
Compare the visible overlap edges. Reject repeated pictures, a single flat fill, an empty crop or initials over any picture.
Keep the initials and two outline icons in Fallback. Compare the ellipsis separately from the five lower pictures.

### Custom shadow

At horizontal coordinate 698 the border occupies rows 1149 through 1151.
Rows 1152 through 1159 have gray channel values 226, 235, 242, 247, 252, 254, 254 and 255.
The image shows a dark edge followed by a gradual return to white.
Compare the fade beneath the circle and along its lower sides. Check the entire border for breaks.
Reject a missing fade, a hard gray ring, a rectangular shadow or a clip at the bottom edge.
Check Custom shape separately. Its neutral edge must not acquire the same shadow.
Do not require identical compressed pixel values. Keep the original image unchanged.
