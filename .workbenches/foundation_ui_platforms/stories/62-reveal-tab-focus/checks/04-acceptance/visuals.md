# Reveal Tab Focus visual comparison

Use the [original light Kit capture](../../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg).
It measures 1141 × 1399 pixels. Coordinates start at the top left and increase right and down.
The numbers below describe the capture at its original size. Pixel ranges include both endpoints. Glyph edges are approximate.

## Page header

[Kit header](../../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

The white page starts at x 255 below the window strip at y 34.
The left divider ends the navigation column at x 254. The selected row starts near (12, 807).
Read **Reveal Tab Focus** in bold black near (271, 61).
Read “Scroll areas keep the focused control in view during keyboard navigation.” in gray near (271, 100).
Both lines start 16 pixels from the page edge. The title is about 1.5 times the description size.
A thin pale gray line crosses the page at y 135. No icon precedes the title.
Exclude window controls, the pointer and navigation icons from the example.

## Nested scroll areas

[Kit section](../../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

This is the only section. Read “Nested scroll areas” in medium gray near (271, 156).
Read “Click Field 1, then press Tab or Shift+Tab. Fields 5–10 scroll inside the form.” near (271, 179).
The smaller, muted instruction stays on one line. The two lines share the page title's left edge.

| Measured part | Position and size in screenshot pixels |
| --- | --- |
| White example frame | x 271–1124, y 203–460. Size 854 × 258. Thin pale gray rounded outline. Equal 16 pixel side margins. |
| First four labels | x 518. Text centers near y 248, 292, 336 and 380. |
| First four inputs | x 590. Top edges at y 232, 276, 320 and 364. Each measures about 280 × 32. |
| Input text | x 601. Regular gray text aligns vertically with each label. Thin pale rounded borders surround white interiors. |
| Inner outline | x 518–869, y 408–443. Visible size 352 × 36. |
| Fifth row | Label starts near x 519. The input spans x 591–852 and visible rows 417–443. Its visible height is 27 pixels. |
| Lower clip | Row 444 starts the white gap. The fifth input loses its last five rows, including its bottom border. |

The first four pairs read Field 1 through Field 4 beside Value 1 through Value 4.
Field 5 and Value 5 remain legible. Rows 6 through 14 are below the clip.
No field has a visible focus ring in this capture. No persistent scrollbar, icon, reset button or second example appears.
White space continues below the frame to the status strip near y 1370.

### Source dimensions and order

[Kit rows and scroll containers](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L30-L101)
and [section wrapper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L444)
define these rules. The conversions use a 16 pixel root font. Only the 112 pixel inner height uses an explicit pixel height.

- Center the outer column horizontally. Use full available width up to 384 pixels and height 224.
- Apply 12 pixels of padding except 20 on the right. Separate rows by 12 pixels.
- Keep the muted small label 64 pixels wide. Leave 8 pixels before the flexible input. Center both vertically.
- Place Fields 1–4 above the inner window and Fields 11–14 below it.
- Give the inner window the full content width, 352 pixels at maximum. Keep its height fixed.
- Use a one pixel theme border, theme corner radius and hidden overflow around the inner scroll area.
- Place Fields 5–10 inside. Use 8 pixels of vertical padding, 16 on the right and 12 between rows.
- Pair each label `Field N` with the empty hint `Value N` for the same number from 1 through 14.
- Use medium weight for the section title and extra small muted text for its description.
- Use the large theme radius on the section frame. Clip horizontal overflow.

### Reject these differences

Reject missing, repeated, reordered or extra sections, fields, icons and actions.
Reject a stretched column, shifted labels, equal inner and outer input widths, or an inner window that shrinks to fit.
Reject a fully exposed fifth row on entry, text outside either clip, or focus that skips a row.
After each key, check the complete focused label and input. Scroll the inner form alone and verify its frame stays fixed.
Type Draft in Field 10. Leave the inner form and return. Reject a lost value or a visible placeholder prefix.

### Painted outlines and clipping

The [default theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/mod.rs#L811-L812)
sets the normal radius to 6 pixels and the large radius to 8 pixels.
The [light colors](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json#L17-L37)
use neutral-200 for borders and input borders.
Measured gray samples range from 224 at (518, 420) to 230 at (591, 443) on a 0–255 scale.
The tests allow that range for opaque neutral strokes. They compare the painted rectangle with its clipping mask.

### Manual evidence still needed

Repeat these steps locally and through the in-process server. Save each comparison at original size.
The paint commands cannot prove that later layers leave the final pixels visible.

1. Open the light example at 1141 × 1399. Leave both scroll areas at the top. Move the pointer away.
2. Inspect the top left inner corner. Expect white at (518, 408) and pale gray at (524, 408).
3. Trace the one pixel sides at x 518 and 869. Reject square corners, breaks or a missing border.
4. Inspect the fifth input at x 591 and 852. Expect gray at row 443 and white below it.
5. Check (700, 448) for white. Reject a horizontal closing line there. Check the frame stroke at (700, 460).
6. Scroll the outer form until the entire inner window appears. Check both lower corners and the complete fifth input.
7. Scroll inside to Field 10. Verify the same stationary rounded frame and a complete bottom stroke on that input.
8. Tab out and back with Shift+Tab. Type Draft. Check the caret after Draft and the absence of Value 10.
9. Reduce the available column width below 384 pixels. Check that inputs contract and labels keep their width.


The desktop checks read declared placeholders and actual drafts. Inspect painted placeholder text, replacement, caret and focus ring separately.
Check font family, size, weight, color, border stroke, corner radius, scrollbar appearance and painted clipping by eye.
Check exact page offsets, header margins, frame side margins, blank space, text insets and narrow width behavior separately.
Inspect unnamed decorations and the appearance of rows after scrolling. The capture shows no interaction or dark theme.
No dark Kit image establishes color values. Record that comparison as open.
