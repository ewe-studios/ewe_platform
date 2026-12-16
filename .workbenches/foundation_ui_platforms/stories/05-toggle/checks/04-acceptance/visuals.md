# Toggle visual comparison

Use the [original light image](../../../../design/explorer-review/reference/light/80-toggle.jpg) and [Kit source](../../research/01-source.md).
The [18 scenarios](gallery.feature) specify the exact English text and changes.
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
Frame (271, 392, 854, 176). Center small medium-weight Ghost and Outline labels at y 421 and 500.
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
Frame (271, 808, 854, 110). Day, Week and Month share one outline at (620, 825, 155, 32).
Dividers sit near x 662 and 715. Only Week has a pale gray fill.
After 12 pixels, center Compact, Comfortable and Spacious at y 885. Text spans approximately x 574 to 821.
These separate borderless choices have 8-pixel gaps. No density starts selected. Neither row has icons.
Reject two selections in one row or a change to the other row. A second activation clears the choice.

## Remaining manual checks

Compare actual glyph strokes, font faces, weights, baselines, text widths, exact colors, fills, radii and focus rings.
Check vertical border seams, menu check marks, unexpected unnamed content, clipping during scroll and the outer page margins.
The automated checks use named bounds, image sources, text, top and bottom borders, focus and values.
They cannot prove exact raster appearance. Only the light Medium capture exists.
Dark mode, narrow layout, open menu, other sizes and changed states need separate interaction review.
