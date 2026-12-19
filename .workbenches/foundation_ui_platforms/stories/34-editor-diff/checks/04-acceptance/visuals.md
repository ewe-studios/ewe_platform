# Editor Diff visual checks

Use the [light Kit capture](../../../../design/explorer-review/reference/light/27-editor-diff.jpg) at 1141 × 1399 pixels.
Coordinates start at the top left. The first coordinate runs right. The second runs down.
Measurements describe this capture only. Text positions and sampled colors are approximate because the image uses lossy compression.
Use the [Kit source](../../research/01-source.md) for layout rules at other sizes.

## [Page heading](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

- **Capture.** The sidebar ends at x=254. Its selected row reads “Editor Diff” below DropdownButton and above Editor.
  The white detail area starts below y=33. The large bold black “Editor Diff” starts near (271,61).
  Below it, gray regular text starts near (271,100). It reads “Compare two source versions with ordinary or center-facing gutters.”
  A thin gray rule at y=135 spans the detail width. Keep the shared left inset of 16 pixels.
- **Checks.** Keep the title above the description. Reject an unspaced “EditorDiff”, extra icons, a second heading, truncation or overlap.
  Keep both lines outside the scrolling source.

## [Toolbar and Options](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

- **Capture.** The only button occupies approximately x=1056–1124 and y=152–175. Its right edge matches the comparison.
  Center the small black “Options” label inside a white rounded rectangle with a fine gray outline.
  The menu starts closed. No icon, reset button or line-number switch appears.
- **Source.** The full-width toolbar aligns its contents right. The vertical stack uses `gap_3()` before the comparison.
  The capture shows 12 empty pixels between them. Reject left alignment, a stretched button or an extra row.
- **Interaction.** The open menu has one “Gutter layout” group. “Both on left” precedes “Facing center”.
  Only “Facing center” starts checked. One separator precedes “Icons before line numbers”, initially clear.
  Selecting a layout changes only that radio choice. Toggling the last item preserves the layout.
  Reject missing, reordered or additional choices. The capture does not show popup colors or dimensions.

## [Frame and pane headings](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

- **Capture.** The thin gray frame spans x=271–1124 and y=188–1353. The divider at x=697 runs the full height. The interior widths are 425 and 426 pixels after rounding.
  The footer begins at y=1370. The headings occupy the band above the rule at y=228.
  “Original · editor_preview.rs” starts near (284,204). “Modified · editor_preview.rs” starts near (710,204).
  Both use small regular muted gray text on white. Neither has an icon.
- **Source.** Each pane has equal flex weight and zero minimum width. Use one pixel for the frame, divider and heading rules.
  Headings use `px_3()`, `py_2()` and `text_sm()`. Each borderless editor fills the remaining space.
  Reject uneven widths, mismatched baselines, duplicate outlines, clipped headings or scrolling captions.

## [Original and Modified source](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

- **Capture.** Original text starts near x=292. Modified starts near x=768.
  The first row starts at y=237 on pale gray. Row centers start at y=247 and advance by 20 pixels.
  Line 56 reaches the bottom clip. Keep the white background, faint vertical indentation guides and monospaced Rust text.
  Keywords are blue, types purple, strings green, numbers red and punctuation dark.
  Long lines stop inside their pane. Reject wrapping, overflow into the other pane or different baselines.
- **Source.** Both editors use Rust highlighting, folding, read-only text and no soft wrap.
  Compare all 64 numbered lines including blanks and indentation against [both complete documents](../../features/03-story.md#scenarios).
  Line 10 changes `progress: 72.` to `progress: 84.`. Line 38 replaces “Everything is moving on schedule.”
  The replacement reads “One milestone needs attention before the release can go ahead, and two reviews are still waiting on it.”
  Lines 44 and 51 change `.gap_3()` to `.gap_4()`. Reject any other change or a numbered line 65.

## [Gutters, highlights and scrolling](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

- **Capture.** Gray numbers flank the divider near x=652 and x=736. The red minus centers near x=685 and the green plus near x=710.
  Tinted bands run from x=282 to the divider and from the divider to x=1113.
  The bands occupy y=417–436, 977–996, 1097–1116 and 1237–1256 inclusive. Each band fills one 20-pixel row.
  Samples at (286,427) and (1095,427) give approximately `#fbe7e8` and `#e4f6e8`.
- **Source.** Use danger and success backgrounds at 12 percent opacity and matching Minus and Plus icons.
  Only lines 10, 38, 44 and 51 receive them. Reject swapped signs, extra marks, partial bands or hidden numbers.
  Fold controls stay closest to the text. Read the following columns from left to right.

| Layout | Icons before line numbers | Original | Modified |
| --- | --- | --- | --- |
| Facing center | Clear | text, number, minus | plus, number, text |
| Facing center | Checked | text, minus, number | number, plus, text |
| Both on left | Clear | minus, number, text | plus, number, text |
| Both on left | Checked | number, minus, text | number, plus, text |

- **Interaction.** Original has a left vertical track with Facing center and a right track with Both on left.
  Modified keeps its right track. Horizontal tracks stay below the text. Drag either thumb and compare row positions before release.
  Reject drift, coupled horizontal offsets or a moving gutter. Fold line 9 in either pane. Only its own body disappears.

## [Inspect menu labels and painted details](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

Use the light theme in Local and signed Server modes. Start at the top with Facing center selected.
Compare the original image at native size. Use the relative positions at other widths.

1. Open Options. Read “Gutter layout” once above “Both on left”. Try to focus the heading with the arrow keys.
   The heading cannot select a layout. Check the separator between “Facing center” and “Icons before line numbers”.
   Choose “Both on left”. Reopen Options. Only that layout carries the check. The heading stays above the choices.
2. Close the menu and restore Facing center. Enlarge line 10 without changing the application scale.
   The captured minus spans approximately x=681–688 at y=426–427. The plus spans x=706–713 at y=426–427.
   Its vertical stroke spans y=423–430 at x=709–710. Check the same shapes on lines 38, 44 and 51.
   The Minus drawing in `crates/assets/assets/icons/minus.svg` has one horizontal stroke.
   The Plus drawing in `crates/assets/assets/icons/plus.svg` adds a centered vertical stroke.
   Both use rounded ends and a stroke width of two units on a 24 by 24 canvas.
   Reject a typed sign, fallback image, missing stroke, reversed color or duplicate marker.
3. Inspect the spaces beside each changed value and the gutter on the same line.
   Confirm one continuous pale red band under Original and one pale green band under Modified.
   Check lines 9 and 11 for stray tints. Compare the four band positions above.
   The paint check allows four units per color channel for compressed image samples.
4. Read the red numbers 72 and 84 on line 10. Compare the dark blue spacing calls on lines 44 and 51.
   Scroll line 38 horizontally until both quoted messages can be read. Check green string text against the unchanged strings on line 45.
   The Kit adds a row background only. Reject an extra colored rectangle behind a changed word, digit or spacing call.
   The desktop driver reads image keys, bounds, fallback state and solid rectangles. It cannot establish the final strokes or individual token colors.
5. Toggle the icon order. Repeat steps 2–4 using the gutter table for the new positions.
   Scroll until line 64 is visible. Check that lines below 51 have no change marks or colored bands.

## Evidence still required

The capture covers only the light opening state. Check the following details separately in Local and signed Server modes.

- Inspect the sidebar selection, page insets, exact type sizes and weights, button corners, borders and footer spacing.
- Inspect the menu heading, separator, check glyphs, item count and popup placement.
- Inspect syntax colors, indentation guides, icon shapes, tints, active row, clipping and dark theme.
- Check independent folds, horizontal offsets on line 38, fixed gutters, track placement after layout changes and alignment across successive frames.
- Check the exact paste value 91 manually. The desktop driver copies the other pane's value for its paste attempt.
- Record each difference against the Kit image. No matching product capture or runtime result accompanies this specification.
