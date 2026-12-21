# Tree visual checks

[Original light Kit image](../../../../design/explorer-review/reference/light/83-tree.jpg) · [Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L216-L336) · [Section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L391-L445)

The image measures 1141 × 1399 pixels. Coordinates start at the top left. Border coordinates include both endpoints.
Source values use logical pixels or named theme settings. Only the initial Mac light state has an image.

## [Tree and Select Item](../../../../design/explorer-review/reference/light/83-tree.jpg)

**Image.** The sidebar ends at x254. Tree has a gray selection between Tooltip and VirtualList.
The bold dark Tree heading starts near (271,61). A thin gray line crosses the white pane at y135.
The single white outline button starts at (271,152) and measures 95 × 32.
Its centered dark label reads “Select Item” in smaller type than the heading.
The button has a thin light gray border, rounded corners and no icon.
Reject a centered button, clipped text, a filter, reset control or extra toolbar action.

**Source.** Place the button first in a horizontal group. Stack that group and the section at full width with `gap_3`.
Select Item chooses one loaded root. With no roots it changes nothing.

## [File tree heading and frame](../../../../design/explorer-review/reference/light/83-tree.jpg)

**Image.** Align “File tree” at x271 and the following instruction at x410 on the same line near y206.
Both use muted gray text. The instruction ends near x1124.

> Press `enter` to rename. Right-click for context menu. The frame shows the tree's keyboard focus.

The rounded outer box spans (271,228) to (1124,817). It measures 854 × 590. Its gray outline leaves 16 pixels at the pane edges.
The white inner frame spans (458,245) to (937,784). It measures 480 × 540. Each side inset measures 187 pixels.
Leave about 17 above and 33 below. Reject a stretched list, left alignment or a second example below.

**Source.** The section uses a medium title, top alignment, space between labels and `gap_4`.
Its outline uses the large theme radius and hides horizontal overflow.
The centered content width is 480. The tree height is 540 with `p_1`, theme radius and a one-pixel border.
Keyboard focus changes the border from `border` to `ring`. Moving focus away keeps selection.

## [File tree rows](../../../../design/explorer-review/reference/light/83-tree.jpg)

**Image.** Dark outline symbols center near x483. Regular dark labels start near x499.
The first center is near y267. Centers repeat every 34 pixels with no dividers.
Read the closed folders in order from top to bottom.

1. `.agents`, `.cargo`, `.claude`, `.claude-plugin`, `.github`
2. `crates`, `docs`, `examples`, `script`, `skills`, `tests`, `themes`, `website`

Folded-page symbols precede `.gitignore` and `.rustfmt.toml`.
The last visible ink of `theme-schema.json` reaches y779. The white padding occupies y780–783 before the border at y784.

### Check the Mac lower edge manually

1. Open Tree in the captured Mac checkout with Default Light at 1141 × 1399. Repeat in both delivery modes.
2. Return the inner list to the top. Leave every folder closed. Move the pointer outside the frame.
3. Count exactly 15 complete rows from `.agents` through `.rustfmt.toml`. Compare their order with the list above.
4. Check the last complete row spans y726–759. The sixteenth row starts at y760.
5. Compare the cropped page symbol and `theme-schema.json` with the [original lower edge](../../../../design/explorer-review/reference/light/83-tree.jpg).
6. Expect only 20 pixels of that row through y779. Reject any seventeenth row, extra ink below y779 or complete sixteenth row.
7. Scroll down one row inside the frame. Verify the full filename appears and the frame stays fixed.
8. Return to the top. Confirm the same crop. Record the capture and mode.

The desktop check intersects measured row bounds with the inner viewport. It cannot read clipped glyph pixels.
Use the browser sample only for the browser cases. Its first row reads `gpui-component` and never substitutes for the Mac checkout.
Reject missing, extra or reordered visible entries in this checkout. Reject extra disclosure arrows, wrapped rows and paint outside the frame.

**Source.** Each full-width row uses the theme radius and `px_3` horizontal padding.
Left padding equals 12 plus 16 per depth level. Align icon and label horizontally with `gap_2`.
Use Folder for closed branches, FolderOpen for expanded branches and File for leaves.
Selection highlights one row. A secondary click marks its target separately. Do not shift the text on selection.
The browser sample uses the [browser sequence](../../features/03-story.md#scenarios), independent of the Mac directory.

## [Selection and menus](../../../../design/explorer-review/reference/light/83-tree.jpg)

**Image.** The space below the rows is empty. No selected row, report, menu or action log appears.

**Source and interaction only.** After selection, use `gap_4` below the tree.
Place “Selected Index: 4” left and “Selected:” with secondary text `gpui-component/crates/component/src/tree.rs` right for tree.rs.
Use one full-width line with space between and `gap_3`. Reject an index above the tree or a shortened path.
Right-click tree.rs. Read Open, Rename, Copy, a separator and Delete vertically.
Show Enter beside Rename and a trailing submenu arrow beside Copy. Name precedes Path in the submenu.
A folder omits Open. Reject extra commands, a permanent menu, rename field or confirmation dialog.

## Open observations

Inspect the actual glyph strokes, radius, font weight, exact colors, focus ring, secondary highlight and clipping by eye.
Check the complete Mac scroll range, menu anchor, shortcut glyph, submenu arrow, separator paint and report text contrast during interaction.
The still image gives no dark theme, browser, selection or menu measurements.
Check action logs, clipboard preservation with seeded text and file effects separately. A closed menu alone cannot prove dispatch.
