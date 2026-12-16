# Rating visual checks

## Measured light image

Use the [original Kit capture](../../../../design/explorer-review/reference/light/56-rating.jpg), 1141 × 1399 pixels.
Measure from the upper left. Rectangles give left, top, width and height. Text anchors approximate the visible ink.
The sidebar divider sits at x 254. The selected Rating strip spans (12, 456, 230, 28).
The white detail area has 16 pixels of inset on each side.
Bold black “Rating” starts near (271, 61), above muted “A simple interactive star rating component.” near (271, 100).
The horizontal rule sits at y 135. The right-aligned “Size: Medium” button occupies (1020, 152, 105, 24).
Check its thin gray rounded outline and dark regular label. Reject four exposed size choices.

Each section has one left-aligned medium-weight gray heading and one white rounded box with a thin light gray outline.
The five stars form one centered horizontal group. Their centers lie at x 658, 678, 698, 718 and 738.
The group spans 100 pixels including padding. Adjacent boxes have 68 pixels between them, including the next heading.
Reject a shifted group, extra caption, filled background, wrap, clipping, missing star, sixth star or fourth box.
Keep the area below Color empty down to the footer at y 1370.

### 1. [Default](../../../../design/explorer-review/reference/light/56-rating.jpg)

Place “Default” near (271, 192) below the toolbar.
Place the smaller muted “Select a value directly from the rating.” near (271, 215).
The box occupies (271, 239, 854, 54). At y 266 show three gold fills then two dark outlines.
Hover on four changes its outline to gold. It stays hollow until activation. Leaving restores the dark outline.

### 2. [Disabled](../../../../design/explorer-review/reference/light/56-rating.jpg)

Place “Disabled” near (271, 333) without a description. The box occupies (271, 361, 854, 54).
At y 388 show two green fills and three dark outlines. Preserve full color. Reject hover emphasis, focus or selection changes.

### 3. [Color](../../../../design/explorer-review/reference/light/56-rating.jpg)

Place “Color” near (271, 455) without a description. The box occupies (271, 483, 854, 54).
At y 510 show three green fills then two dark outlines. Use green for hover.
Selecting five here leaves Default at three. Selecting four in Default then shows four in both.

## Source dimensions and states

- [Story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L54-L104) uses a full-width column with `gap_3`.
  Default uses `w_128`. Disabled and Color each use 480 logical pixels inside their frames.
  These inner widths do not set the outer border width.
- [Section and toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L389-L610) use `mb_6`, `gap_1` between title and caption, `text_xs` for captions and `radius_lg` for corners.
  Center the contents and hide horizontal overflow. List XSmall, Small, Medium and Large in order. Check only the current size.
- [Icon sizing](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/icon.rs#L264-L270) gives 12, 14, 16 and 24 logical pixels at a 16-pixel root.
  [Rating](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/rating.rs#L141-L227) adds two pixels per side with `p_0p5`. Keep the targets adjacent without shrinking or wrapping.
  Keyboard focus adds a rounded two-pixel ring. Each named star reports whether it belongs to the filled prefix.
- [Light theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json) uses yellow-600 (#ca8a04), green-600 (#16a34a), neutral-950 outlines, neutral-500 muted text and neutral-200 borders.
  Use StarFill for committed stars and Star for the remainder. Hover changes color alone.

## Separate visual review

Check actual glyph paths, painted tint during hover, font metrics, focus ring, border shade, corner radius and antialiasing in captures.
Named elements cannot prove the absence of anonymous duplicates, extra captions or content below Color.
Check clipping at narrow widths, menu placement and the dark palette separately. No dark Rating capture exists.
The still image cannot prove dispatch counts or state transitions. Run the [interaction cases](gallery.feature) in both modes.
