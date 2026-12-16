# Diff visual checks

[Original Kit capture](../../../../design/explorer-review/reference/light/24-diff.jpg) · [Kit story](../../research/01-source.md) · [All interaction cases](gallery.feature)

## Measurement method

The light image measures 1141 by 1399 pixels. The origin is the top left.
Each rectangle gives left, top, width and height in image pixels. The right and bottom edges are exclusive.
These are estimates from the original image. Allow two pixels for edge rounding in automated comparisons.
Text locations describe visible ink. They do not specify the text container size.
The image covers only the initial Unified state. The source supplies the other states.

## Measured opening view

| Section and local image | Position, appearance and rejection checks |
| --- | --- |
| [Frame](../../../../design/explorer-review/reference/light/24-diff.jpg) | The white content starts at x 255 below the top bar at y 34. The left navigation ends at x 254. Diff is the single gray selected row near y 995. The bottom strip begins at y 1370. Reject overlap with the sidebar or bottom strip. |
| [Page heading](../../../../design/explorer-review/reference/light/24-diff.jpg) | Start at x 271, 16 pixels from the content edge. Show bold black “Diff” near y 61. Put regular gray “Readonly unified and Git patches, merge conflicts and source files, with review comments.” near y 100. The title has about 1.5 times the description text height. Keep both on single lines. A thin gray rule crosses the pane at y 135. |
| [Left toolbar](../../../../design/explorer-review/reference/light/24-diff.jpg) | The first rounded group occupies (271,152,111,24). Unified has a light gray fill and uses about 58 percent of the width. Split has a white fill. Separate them with a thin gray line. After eight pixels, place two equal arrow buttons in (390,152,48,24). Center thin black ArrowUp and ArrowDown icons in that order. Reject text arrows, detached buttons, reversed order or a change counter. |
| [Right toolbar](../../../../design/explorer-review/reference/light/24-diff.jpg) | Keep the middle clear from x 438 to 824. Place the white search field at (824,152,224,24). Inset gray “Find in the diff” about eight pixels. Place “Options” at (1056,152,69,24). Use thin gray rounded borders and centered regular black button text. Reject a second row, a visible menu or extra toolbar actions. |
| [Example and file](../../../../design/explorer-review/reference/light/24-diff.jpg) | Put medium black “Pull request” near (271,195). The thin gray rectangular patch border occupies (271,222,854,512). The white file header spans the first 32 pixels. Center ChevronDown near (286,238). Start “src/retry.rs” near x 300. Align smaller gray “+3 −3” about 13 pixels from the right edge. Reject an extra file tab or misaligned totals. |
| [Hunk headings](../../../../design/explorer-review/reference/light/24-diff.jpg) | A hunk is a group of supplied lines. Use pale gray bands about 24 pixels high at y 255, 447 and 719. Start small gray text at x 284. Show `@@ -9,7 +9,7 @@ impl Default for RetryPolicy {`, `@@ -18,7 +18,7 @@ impl RetryPolicy {` and `@@ -29,4 +29,4 @@ impl RetryPolicy {`. Clip the third band at the lower border. Reject missing ranges or a third change visible below the border. |
| [Source and gutters](../../../../design/explorer-review/reference/light/24-diff.jpg) | The gutter is the number and sign area. Right-align gray old and new numbers near x 306 and 340. Center signs near x 373. Start unindented code near x 385. Use monospaced text with a 21 pixel pitch, dark identifiers, blue keywords, purple types, red numbers and blue italic comments. Show lines 9–15, then 18–24. Leave absent numbers blank. Reject synthetic rows 16 and 17. |
| [Attempt count](../../../../design/explorer-review/reference/light/24-diff.jpg) | At y 342 and 363, place full-width pale red then pale green rows. Line 12 changes `max_attempts: 3,` to `max_attempts: 5,` at x 479. Use a red minus then green plus. Emphasize only the digits near x 588. Keep line 13 white with `base_delay: Duration::from_millis(100),`. Reject a tint on unchanged text or a repeated number on the opposite side. |
| [Delay and warning](../../../../design/explorer-review/reference/light/24-diff.jpg) | Start the red old row at y 534 and the decorated yellow-green new row at y 555. Both expressions begin near x 448. Line 21 changes `self.base_delay * attempt` to `self.base_delay * 2_u32.pow(attempt.min(6))`. Stronger fills start near x 588. Center the dark outlined TriangleAlert near (358,566), between the new number and plus. Reject a warning on the removed line. |
| [Review](../../../../design/explorer-review/reference/light/24-diff.jpg) | The white review spans approximately (272,577,852,79) with thin horizontal gray rules. Align medium black “Alex” at x 284 and smaller gray “Review comment” at x 320 near y 596. Right-align “Resolve” near x 1107. At x 284 and y 626 show “Should callers be able to configure the 6.4-second delay cap?” in regular black. Line 22 resumes below the rule. Reject an overlapping, detached or duplicate comment. |
| [Overflow](../../../../design/explorer-review/reference/light/24-diff.jpg) | Keep the rest of the pane white below y 734. Scroll within the patch. Reject a footer, copy counter, extra heading, horizontal spill or clipped review on opening. |

## Source dimensions and other states

These values come from [DiffStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs) and the [Diff renderer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/diff/mod.rs).
A root font unit is the size of the window base font. The image scale corresponds to 16 pixels per unit.
The links below identify the opening area that changes. No separate capture shows these states.

- [Toolbar and patch](../../../../design/explorer-review/reference/light/24-diff.jpg) use full width. The field spans 14 root font units and the patch height is 32 units.
  The outer gap uses `gap_3`. The toolbar, example and review use `gap_2`.
  Source row height equals 1.6 times the monospaced font size.
  Each gutter width equals 0.7 times that size times the digit count, plus one root font unit.
- [Display modes](../../../../design/explorer-review/reference/light/24-diff.jpg) use one stack in Unified and two aligned halves in Split.
  Keep the original left and modified right. Leave the absent side empty. Reset horizontal offsets on a mode change.
  Preserve the source anchor within the scroll limits. Keep file headings pinned. Use ChevronRight for a closed file.
  Omit counts for metadata-only entries. Do not draw zero totals.
- [Options](../../../../design/explorer-review/reference/light/24-diff.jpg) opens from the right button. Use one vertical menu with five submenus.
  In order show Example, Context, Inline changes, Hunk separator and Change indicator.
  Separate the three switches below them. Check Tint changed lines only. Leave Highlight hovered line and Wrap long lines clear.
  Use the eleven example names in [gallery order](gallery.feature). Check Pull request initially.
  Show Three context lines, All supplied context, a separator, Expand all and Collapse all.
  Show Words, Characters and Whole lines. Show Hunk header, Hidden line count and Divider.
  Show Signs, Bars and None. Check the first choice in each group. Reject duplicate checks or a flat toolbar.
- [Source states](../../../../design/explorer-review/reference/light/24-diff.jpg) retain indentation and numbers. Tint uses the status color at 12 percent opacity.
  Bars occupy three pixels within the indicator area. Divider uses `h_1`. Metadata and hidden line counts use `h_6`.
  Wrap long lines under the same number. Keep unwrapped ends reachable horizontally.
  Use ArrowDown toward later lines and ArrowUp toward earlier lines. Reveal 20 rows per step.
  Use ChevronsUpDown for full expansion above 20 hidden rows and ChevronDown otherwise. Omit directions outside the file.
- [Review states](../../../../design/explorer-review/reference/light/24-diff.jpg) keep Alex and replace Review comment and Resolve with Resolved and Reopen.
  Hide the question until reopening. Show Plus on hover. Insert a new comment below the final selected line.
  Keep the warning on modified line 21. Its tooltip reads “Possible overflow”.
  Clicking it shows “2_u32.pow(attempt) overflows for attempts above 31”.
- [Other examples](../../../../design/explorer-review/reference/light/24-diff.jpg) replace the current sample in the same frame.
  Use the exact [fixture text, order, alternatives and negative cases](gallery.feature). Keep the review and warning exclusive to Pull request.
  Never show the eleven fixtures as eleven simultaneous panels.

## Remaining visual evidence

The desktop checks inspect named bounds, text, assets, selection, clipboard and painted rectangles.
Compare the following manually against the image or a new capture from Kit.

- Check font family, weight, italic style, baseline, glyph shape and syntax colors.
- Check precise tint blending, border widths, corner radii, background colors and blank space outside named elements.
- Check native title bar, sidebar selection, status strip, search placeholder and any unnamed extra controls.
- Check pinned header movement, horizontal scroll reset, wrapped continuation indentation and clipping during scrolling.
- Check menu placement, tooltip timing, notification placement, hover animation and focus appearance.
- Obtain separate references for Split, other examples, dark appearance and narrow widths before claiming a visual match.

## Additional source-only sections

- [File notices](../../../../design/explorer-review/reference/light/24-diff.jpg) replace the source below the heading. Use full width, muted small text, `px_3`, `py_2` and `gap_1`.
  The rename heading reads “src/retry.rs → src/retry_policy.rs” with “Renamed” on the right.
  Show “similarity index 100%”, “rename from src/retry.rs” and “rename to src/retry_policy.rs” in order.
  For scripts/review.sh show “old mode 100644” then “new mode 100755”.
  End each notice with the larger “No text changes in this patch”. Reject source rows and zero counts.
- [Conflicts](../../../../design/explorer-review/reference/light/24-diff.jpg) use one column with “Conflicts” in the file heading.
  Use full-width `h_6` bands, `px_3`, `gap_2`, muted small text and conflict tint at 25 percent opacity.
  Put “Current change” and “HEAD” on the left. Align Accept Current, Accept Incoming and Accept Both to the right.
  Put “Incoming change” and “retry-backoff” above the second alternative. Omit change signs.
  After a choice, show “Accepted current change”, “Accepted incoming change” or “Accepted both changes” beside Undo.
  Reject leftover actions or a rejected alternative. Undo restores both groups.
