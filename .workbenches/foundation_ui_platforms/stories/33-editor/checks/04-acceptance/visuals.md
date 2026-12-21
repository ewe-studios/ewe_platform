# Editor visual comparison

[Original light Kit image](../../../../design/explorer-review/reference/light/28-editor.jpg) · [Kit story](../../research/01-source.md) · [Exact documents and interactions](../../features/03-story.md#scenarios)

## Measurement method

Use the unscaled 1141 × 1399 image. Coordinates start at the upper left. Count both endpoints for image pixels.
Desktop bounds exclude the right and bottom edges. For example, the last painted row is 1353 and the bottom bound is 1354.
The image shows Code only. Other sections use [Kit source dimensions](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L358-L514).
A source pixel describes a layout request. The available width can change the result.
For each mode, record the measured bounds and a capture for each state. Compare at the same size before testing overflow.

## Heading and detail area

[Light image, top right](../../../../design/explorer-review/reference/light/28-editor.jpg)

- Image pixels. The sidebar ends at x 254. The detail area runs from x 255 to 1140 below y 33.
- The heading “Editor” starts near (271, 61). Use large bold black text on white.
- The gray, smaller description begins near (271, 100). It reads “Code editor with theme-aware syntax highlighting and folding.”
- A fine gray divider spans the detail area at y 135. Content has about 16 pixels of horizontal inset.
- Keep both lines left aligned. Reject a second heading, a missing period, an icon beside the title or clipped text.

## Toolbar

[Light image, row above Code](../../../../design/explorer-review/reference/light/28-editor.jpg)

- Image pixels. Code, Decorations and Completions begin near x 271, 322 and 416. Their text centers sit near y 170.
- Leave about 16 pixels between labels. Use regular dark text. A thin gray rule ends near x 553 at y 187.
- The dark underline spans x 271–305 under Code. Move it to the selected label. Never underline two tabs.
- Options occupies about 69 × 24 pixels at (1056, 158). Use a fine pale rounded border, white fill and centered dark text.
- Align its right edge with Code. Reject extra buttons, icons, filled tab pills, overlap or a wrapped second row at this width.
- Source dimensions. The tab bar requests 420 pixels. The toolbar group takes available width and aligns Options right.
- The vertical stack uses `gap_3`. The visible gap from the rule to the editor is about 12 image pixels.

## Code

[Light image, numbered editor](../../../../design/explorer-review/reference/light/28-editor.jpg) · [Full source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_preview.rs)

- Image pixels. The thin rounded gray border spans (271, 200) to (1124, 1353). Leave about 16 pixels above the footer.
- The active pale row spans x 272–1113 and y 209–228. The first number is dark. Other numbers are muted gray.
- Right align numbers near x 302. Start monospace text at x 325. Advance rows by 20 pixels and indentation guides by about 31 pixels.
- Use faint vertical guides, blue keywords, purple types, red numbers and green strings. Keep punctuation dark.
- The second import wraps before `v_flex` at x 325. Give the continuation no number. Preserve blank lines.
- Compare all 64 lines with the source. The image ends at line 56. Scroll inside the editor to reach line 64.
- Reject a short preview, missing lines, permanent extra icons, clipped imports, duplicated numbers or a second editor.
- Source dimensions. The editor fills remaining space. Use four spaces per indentation level. Folding lines 9–11 must preserve the original text.

## Options

[Light image, closed Options anchor](../../../../design/explorer-review/reference/light/28-editor.jpg) · [Menu source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L369-L424)

- Source only. Open one dropdown from Options. Keep the toolbar and document in place. Separate the following groups with rules.
- Start with Readonly clear. Then show Font family with Theme default, Menlo, Consolas and Monaco.
- Follow with Font size in order 11, 13, 16 and 20. End with Completion highlight in order Prefix, Contains and Characters.
- Check Theme default, the current theme monospace size and Prefix initially. Use one check per matching group.
- Reject fold commands in this menu, missing separators, duplicate checks, truncated labels or unreachable items.
- The source delegates popup width, insets, border, colors, check shape, font and scrolling to the menu component. No open image establishes pixel values.

## Decorations

[Light image, shared editor bounds only](../../../../design/explorer-review/reference/light/28-editor.jpg) · [Decoration source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L163-L357)

- Source only. Replace Code inside the same full editor area. Keep the toolbar, selected font, border and scrolling region. Compare all 12 lines in [the document](../../features/03-story.md#scenarios).
- Keep blank lines 5, 7 and 9. Set the gutter gap to half the root font size. Use the theme family for numbers.
- Set numbers to three quarters of the root font size. Use foreground for the active number and muted foreground elsewhere.
- Row 1 uses bold danger text over a warning background at 20 percent opacity. Color uses bold italic success text.
- Italic uses italic information text. Underline has a two-pixel wavy warning line. Keep the remaining letters plain.
- Fill only “marks a tracked range.” on row 6. Frame only “outlines a tracked range.” on row 8. Exclude both prefixes.
- Mark rows 3 and 4 as modified and created. Place the deletion at the start of row 6.
- Repeat these marks in the left scrollbar lane at 60 percent opacity.
- Align Plus, Minus and StarFill with rows 10, 11 and 12. Use success, danger and information colors respectively.
- Tint the first two rows at 12 percent opacity in their icon colors. Reject a Bookmark tint, swapped icons or extra marks.
- Insert a line above Added. Move all three icons down once. Delete the Added: prefix. Reject a stale plus or tint.

## Completions

[Light image, shared toolbar only](../../../../design/explorer-review/reference/light/28-editor.jpg) · [Completion source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L493-L514)

- Source only. Place “Type fl or log to compare highlights.” at the left above the empty editor in small muted text.
- Use `gap_2` between the hint and field. The field takes the remaining height. Keep its border and selected typography.
- Compare complete ordered results and emphasized letters with [the query matrix](../../features/03-story.md#scenarios). Keep the list distinct from document text.
- Prefix fl gives flag. Contains log gives dialog_log then catalog. Characters fl gives flag, profile, file_loader then fallback.
- Reject duplicate, clipped, overlapping or extra rows. Reject an icon or label added to the hint. No list remains after Escape or an unmatched query.
- The source delegates popup margins, font, highlight colors, icons, borders and overflow to the editor. No popup image establishes pixel values.

## Remaining manual observations

The desktop checks cannot establish these details from named bounds and draft values.

- Heading weight, divider, sidebar inset, exact tab underline, toolbar colors, button corners and label spacing.
- Code border, glyph metrics, actual font family and size, wrap point, active row, line numbers, guides, syntax and comment colors.
- Fold affordance, collapsed rows, preserved numbering, search highlight and Find dismissal.
- Options popup placement, separators, check shapes, clipping and scrolling.
- Decoration font treatments, range edges, gutter spacing, icon identities and positions, tint opacity and scrollbar marks after edits.
- Completion hint geometry, popup clipping, exact emphasized spans, selected row colors and any unexpected word outside the six Kit candidates.
- Dark appearance and all non-Code captures. Record new evidence separately from the single light Kit image.

## Manual regression steps for folding and syntax

Run these steps in Local and signed Server modes. Use English and the light theme at 1141 × 1399.
Save a capture before folding, while folded and after reopening. Include the gutter, caret and next function in each capture.

1. Open Editor and choose Code. Compare the complete text with [the Code document](../../features/03-story.md#scenarios).
2. Check blue `pub`, purple `ProjectOverview`, red `72.` and green `"Everything is moving on schedule."` on lines 4, 10 and 38.
3. Append ` // ready` after the closing brace on line 10. Check that only the comment gets the comment color.
4. Undo the comment. Place the caret between `new` and `(` on line 9.
5. Hover over the number gutter. Check for a 14-pixel ChevronDown beside line 9. Click it once.
6. Check the selected ChevronRight beside line 9. Move the pointer away. The collapsed control stays visible.
7. Check that line 9 retains its header. Check that line 10 disappears and line 11 keeps its closing brace.
8. Check blank line 12 immediately below line 11. The next function starts on line 13 with `fn metric`.
9. Click ChevronRight once. Check ChevronDown and the restored numbers 9, 10, 11, 12 and 13 in sequence.
10. Check eight spaces before `Self { progress: 72. }` on line 10 and four before `}` on line 11.
11. Without moving the caret, type x. Only `new()` changes to `newx()`. Undo and compare all 64 lines again.

[Kit fold button](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/input.rs#L723-L737) defines the glyphs and size.
[Kit gutter handling](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/input/base/element.rs#L2412-L2467) handles the click.
The desktop driver checks the fold command, range, retained draft, next action and subsequent typing through Options.
This command does not prove gutter input or hidden rows. Token roles do not prove painted colors.

## Manual regression steps for tracked marks

1. Open Decorations in each mode. Compare all 12 lines with [the decoration document](../../features/03-story.md#scenarios).
2. Capture the gutter, text and scrollbar together. Check the initial rows below.
3. Place the caret before the D in Decoration styles. Press Enter once. Check that line 1 is blank.
4. Capture the same area again. Compare every mark with the shifted column below. Reject duplicate marks at old positions.
5. If the scrollbar hides, reduce the window height until the document scrolls. Scroll to expose the track and each marked row.
6. Undo the newline. All marks return to their initial rows. Insert a newline immediately before Added: on line 10.
7. Only the last three icons and their associated tints move down. Earlier ranges and scrollbar marks stay at their original lines.
8. Delete exactly `Added:` on row 11. Reject a remaining plus or tint. Minus and StarFill stay on rows 12 and 13.

| Initial row | Shifted row | Expected appearance after inserting the first blank line |
| --- | --- | --- |
| 1 | 2 | Bold danger heading on the warning background at 20 percent opacity |
| 2 | 3 | Only Color uses bold italic success text |
| 3 | 4 | Italic in italic information text, modified gutter strip and matching scrollbar mark |
| 4 | 5 | Underline with a two-pixel warning wave, created gutter strip and matching scrollbar mark |
| 6 | 7 | Deletion at line start in both margins. Fill covers only “marks a tracked range.” |
| 8 | 9 | Frame surrounds only “outlines a tracked range.” |
| 10 | 11 | Success Plus centered beside Added: with a 12 percent success tint |
| 11 | 12 | Danger Minus centered beside Removed: with a 12 percent danger tint |
| 12 | 13 | Information StarFill centered beside Bookmark: with no row tint |

Check the three scrollbar marks in the left lane at 60 percent opacity. Reject literal text signs in place of icons.
The driver checks the shifted text and undo. Record icon shape, alignment, colors, range edges and scrollbar evidence separately.
