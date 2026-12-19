# Toggle visual comparison

Use the [original light image](../../../../design/explorer-review/reference/light/80-toggle.jpg) and [Kit source](../../research/01-source.md).
The [18 scenarios](../../features/03-story.md#scenarios) specify the exact English text and changes.
Coordinates below are approximate image pixels from the upper left. Bounds give left, top, width and height.
The capture measures 1141 × 1399 pixels. Do not use Explorer captures as expected results.

## Source dimensions

The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L61-L240) uses a full-width column with gap_3.
Each example uses w_128 inside the wider centered frame.
[StorySection](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) sets mb_6, gap_1 between heading and description, large rounded corners and hidden horizontal overflow.
[Toggle](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/toggle.rs#L210-L257) centers content with line height 1.25.
At four logical pixels per spacing unit, compare these values.

| Size | Minimum width and height | Horizontal padding per side | Type |
| --- | ---: | ---: | --- |
| XSmall | 20 | 2 | text_xs |
| Small | 24 | 4 | text_sm |
| Medium | 32 | 8 | text_sm |
| Large | 36 | 12 | text_base |

Nonsegmented groups use gap_2. Joined groups share one border and round only the outer corners.
Keyboard focus adds a ring independent of selection. Check focus after Space.

## Measured light image

The content starts after the divider at x 254. The black bold Toggle title starts near (271, 61).
The gray line at (271, 100) reads “Turn an option on or off, alone or in a group.”
Below the rule at y 135, one outlined “Size: Medium” menu occupies (1020, 152, 105, 24).
Reject four permanently visible buttons. Open the menu and verify the source order above and only one check mark.

All four frames share x 271, width 854, center x 698 and 16-pixel page margins.
Each white frame has a thin light gray rounded outline and about 16 pixels of inner padding.
Each medium-weight gray heading aligns with its smaller muted description and the frame's left edge.
About 40 pixels separate each frame bottom from the next heading ink.
All rows use centered dark small text or dark line icons. Medium controls measure 32 pixels high.
Reject missing, extra, reordered, clipped, overlapping or wrapped items at this size.
Reject shifted rows, unequal margins, wrong heights, doubled seams, captions beside icons and extra state summaries.
At narrow widths scroll vertically to each row. Reject horizontal spill or unreachable choices.

### [Default](../../../../design/explorer-review/reference/light/80-toggle.jpg)

Heading y 192. Description y 215 reads “Text and icon toggles with clear selected states.”
Frame (271, 239, 854, 66). One row centers at y 272.
Preview has a pale gray rounded fill at (644, 256, 67, 32).
After an 8-pixel gap, a clear outlined Star glyph centers at (735, 272) inside a borderless square.
Favorite names the action. Do not print Favorite or use a filled star. Either choice can change alone.

### [Variants](../../../../design/explorer-review/reference/light/80-toggle.jpg)

Heading y 345. Description y 368 reads “Ghost and outline treatments for different surfaces.”
Frame (271, 392, 854, 176) includes rows 392 through 567. Center small medium-weight Ghost and Outline labels at y 421 and 500.
Each label precedes its controls by gap_2. The two blocks use gap_4.
Both rows show Bell, Inbox and Check at x 658, 698 and 738. Their centers lie at y 456 and 535.
Each square measures 32 × 32 with 8-pixel gaps. Ghost has no border. Outline has three separate thin rounded borders.
All six start clear. Reject linked states, joined borders, emoji and text substitutes.

### [Group](../../../../design/explorer-review/reference/light/80-toggle.jpg)

Heading y 608. Description y 631 reads “Connected toggles keep related choices together.”
Frame (271, 655, 854, 66). Center the joined outline at (624, 672, 148, 32).
Bold, Italic and Code use plain text with dividers near x 671 and 719.
No gaps or icons. All start clear. Any combination can stay pressed.

### [Single selection](../../../../design/explorer-review/reference/light/80-toggle.jpg)

Heading y 761. Description y 784 reads “One item at a time. Selecting the chosen item again clears it.”
Frame (271, 808, 854, 110) includes rows 808 through 917. Day, Week and Month share one outline at (620, 825, 155, 32).
Dividers sit near x 662 and 715. Only Week has a pale gray fill.
After 12 pixels, center Compact, Comfortable and Spacious at y 885. Text spans approximately x 574 to 821.
These separate borderless choices have 8-pixel gaps. No density starts selected. Neither row has icons.
Reject two selections in one row or a change to the other row. A second activation clears the choice.

## Compare Ghost and Outline

The [Kit paint rules](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/toggle.rs#L225-L251) use the accent for selection and hover.
The [density callback](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L216-L237) changes only density.
The desktop case preserve_variant_paint compares all four border widths, outline colors, fills, icon sources, positions and values after density clears.
It compares selected controls with Preview and clear outlined controls with Day.
It allows no fill, transparent fill or the clear surface for unselected Ghost controls.

Repeat these steps in Local and in-process Server modes. Move the pointer to the title after every click.

1. Open Toggle in light mode at Medium. Use the 1141 × 1399 reference at actual size.
2. Compare each Bell, Inbox and Check stroke with its counterpart below. Reject extra icons and visible captions.
3. Check the three clear Ghost controls for an uninterrupted white surface.
4. Inspect the three clear Outline squares from x 642, 682 and 722 at y 519.
5. Verify four thin gray sides and rounded corners on each square. Reject shared sides.
6. Press Ghost Bell. Only this variant gains the Preview fill. It stays borderless.
7. Press Outline Inbox. Both pressed icons have the Preview fill. Inbox keeps its outline.
8. Choose Compact twice. Check its fill after each click. It appears, then clears. Week stays pressed.
9. Inspect Star and both three-icon rows again. Star stays clear. Only Ghost Bell and Outline Inbox retain selection.
10. Clear both pressed icons. Compare all six with the initial image.

The image has equal red, green and blue channel values at these sample points.
On a scale from 0 to 255, Preview at (648, 260) and Week at (670, 830) measure 243.
The clear Bell interior at (646, 523) measures 255.
At x 600 the Variants borders measure 225. The final frame borders measure 225 and 223.
Rows 568 and 918 measure 255 there. Compression affects edge samples. Use these as visual references.

## Remaining manual checks

1. Overlay the initial captures at actual size. Align the first frame's upper left corner.
2. Check heading baselines, weights, text widths, glyph shapes, radii, seams, margins and missing or extra marks against the image.
3. Tab to Star and press Space twice. Check that the focus ring surrounds only Star throughout both changes.
4. Open Size after each size change. Verify one visible check mark beside the current size.
5. At 640 × 760, scroll to each row. Check complete labels and icons without horizontal clipping.
6. Repeat in dark mode. Check readable labels, distinct selected fills and visible outlines and focus rings.
7. Record the mode, size, action and any difference. Only the initial light Medium view has a Kit capture.

The desktop driver compares paint commands. It cannot verify final raster pixels or establish exact theme colors from the compressed image.
