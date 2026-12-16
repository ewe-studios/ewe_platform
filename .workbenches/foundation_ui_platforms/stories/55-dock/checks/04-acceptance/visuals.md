# Dock visual checks

Use the [light Kit capture](../../../../design/explorer-review/reference/light/25-dock.jpg) at 1141 × 1399 pixels.
Coordinates start at the upper left. The first coordinate runs right. The second runs down.
Measurements below describe this capture only. Text positions use the first visible letter.
Compare the Dock area independently of the host navigation and window frame.

## Source dimensions and rules

The [Dock story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L151-L214) sets zero outer padding.
It requests 220 pixels on the left, 200 on the right and 160 at the bottom.
Preview requests 320 pixels. Editor takes the remaining space. The captured center has only 467 pixels.
Do not force 320 pixels into the capture. Measure the requested width separately with sufficient space.
Each panel uses foreground text and four spacing units of padding on all sides.
The [toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L541-L578) joins small outline buttons at the right.
The story adds two spacing units around them and one border above the workspace.
The [single title row](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/dock/tab_panel.rs#L467-L507) measures 30 pixels high.
It truncates a long title with an ellipsis on one line. The separate Ellipsis icon opens the group menu.

## Measured light image

The content starts at x 255 after the navigation rule. It ends at x 1140.
The white surface samples as #FFFFFF at (300,500).
The inactive strip samples as #F3F3F3 at (415,190).
The vertical rules sample as #E1E1E1 at x 474 and 941 and #E2E2E2 at x 691, all at y 500.
The toolbar rule at y 176 separates the buttons from the workspace. The groups start at y 177.
At x 640, rows 175, 176 and 177 sample as #FFFFFF, #E1E1E1 and #FFFFFF.
The horizontal rule above Terminal samples as #E1E1E1 at (600,1210).
The center rule occupies x 691. The white Editor interior ends at x 690. Preview starts at x 692.
At y 500, columns 690, 691 and 692 sample as #FEFEFE, #E2E2E2 and #FFFFFF.
Use these as image samples. Compression can change nearby pixels.
All five groups have white bodies, dark regular sans serif text and thin light gray boundaries.
Body text looks about 16 pixels high with about 26 pixels between lines.
Keep the 16 pixel left inset. Wrap at words. Reject clipping, overlap, extra cards, shadows and scrollbars at this size.
Each group has one right aligned Ellipsis. No Close, Maximize or Minimize icon appears at rest.

### [Page heading](../../../../design/explorer-review/reference/light/25-dock.jpg)

The white header spans y 34–135. The bold black Dock heading starts near (271,61), at about 24 pixels.
The gray regular description starts near (271,100) on one line above a light gray rule.
It reads “Drag tabs between groups or towards an edge to split the workspace.”
Reject a second heading, a centered title or a description that wraps here.

### [Layout toolbar](../../../../design/explorer-review/reference/light/25-dock.jpg)

The white row spans y 136–175. The joined buttons run from x 863 to 1132 and y 144 to 167.
Save layout, Restore layout and Options share one baseline with centered regular text of about 14 pixels.
The joins sit near x 954 and 1064. Keep eight pixels at the right and above and below.
Use thin gray outlines, square joins and rounded outer corners. Save layout and Options have dark labels.
Restore layout has a pale gray label until Save layout succeeds.
Reject gaps, wrapping, extra icons, a reset control or a status line.

### [Explorer and Search](../../../../design/explorer-review/reference/light/25-dock.jpg)

The left group spans x 255–474 and y 177–1369. It reaches the footer rule.
Its strip ends near y 209. Explorer starts near x 267 on white. Search starts near x 347 on gray.
Both use regular dark text of about 14 pixels. The tab join sits at x 333.
A thin rule at x 438 separates the menu near (457,192).
The body starts near (271,240). It reads “Drag this tab into the center to open it beside the editor.”
The three lines end with “the”, “beside” and “editor.”
Search replaces this body with “Two panels can share one tab group.”
Reject simultaneous bodies or a second left group.

### [Editor](../../../../design/explorer-review/reference/light/25-dock.jpg)

Editor spans x 475–691 and y 177–1209. PanelLeft sits near (493,192) before Editor at x 506.
The menu sits near (673,192). Keep the dark regular 16 pixel heading on white without a gray strip.
The body starts near (491,230). It reads “Drop a tab near an edge to split this group.”
The first line ends with “edge”. Reject a Close icon even when close buttons are enabled.

### [Preview](../../../../design/explorer-review/reference/light/25-dock.jpg)

Preview spans x 692–941 and shares the Editor top and bottom edges.
The regular dark 16 pixel title starts near x 703 on white. Its menu sits near (899,192).
PanelRight follows near (923,192). Keep the icons separate and vertically centered.
The body starts near (707,230). It reads “Drag the divider to resize the two center groups.”
The first line ends with “the”. Reject an equal split or a Preview below Editor in this capture.

### [Outline](../../../../design/explorer-review/reference/light/25-dock.jpg)

Outline spans x 942–1140 and y 177–1369. Its white title row aligns with Preview.
The dark regular 16 pixel title starts near x 953. The menu sits near (1123,192).
The body starts near (957,230). It reads “Side docks resize from their inner edge and collapse from the tab bar.”
The four lines end with “resize”, “edge”, “tab” and “bar.”
Reject a shortened right column or a second PanelRight inside Outline.

### [Terminal and Problems](../../../../design/explorer-review/reference/light/25-dock.jpg)

The bottom group runs from x 475 to 941 and y 1210 to 1369.
PanelBottom sits near (494,1225) in the gray leading cell. Terminal starts at x 525 on white.
Problems starts at x 606 on gray. Both use dark regular text of about 14 pixels.
The strip has joins at x 512 and 592. A rule at x 904 separates the menu near (923,1226).
The body starts near (491,1272). It reads “The bottom dock shares the workspace column.” on one line.
Problems replaces it with “No problems detected.” Reject a full window strip, two bodies or a missing period.

### [Options and changed states](../../../../design/explorer-review/reference/light/25-dock.jpg)

The capture shows Options closed. Use the [menu source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256-L330) for open states.
Panel style opens Auto then Tab bar. Only Auto starts checked.
Lock layout starts clear. One separator follows it. Tab close buttons starts clear.
Collapsed bottom tab bar, Split divider lines and Dock toggle buttons start checked, in that order.
Use a common label column. Reject an extra row or a mark that changes another option.
A collapsed edge uses PanelLeftOpen, PanelRightOpen or PanelBottomOpen in place of its open icon.
The bottom strip remains until its option is cleared. Tab bar gives single panels the same strip treatment as grouped tabs.

## Remaining visual evidence

The desktop observer reads names, roles, marks, enabled states and rectangles.
Check font family, weight, glyph shapes, line breaks, pixel colors, border continuity, corner radii and clipping by image comparison.
Check the menu separator and exact icon drawings separately. An accessible icon name cannot prove its drawing.
The capture supplies no dark theme, open menu, hover, zoom, drag preview, collapsed state or alternate width measurements.
Keep their color, spacing, clipping and placement comparisons open until matching Kit captures exist.

## Manual paint checks for both desktop modes

Use the [original image](../../../../design/explorer-review/reference/light/25-dock.jpg) at one image pixel per display pixel.
Repeat in Local and signed Server modes. Use the light theme and English labels.
Align the workspace origin with (255,177). Match the 467 pixel center width before comparing absolute positions.
Record each capture, the mode, scale, actual samples and result. Keep any unavailable comparison open.

### Split divider lines

The [resize handle](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/resizable.rs#L114-L125) paints its line independently of its drag action.
The observer samples whole percentages or positions inside a border. Neither guarantees a sample on the single painted column.

1. Open Dock. Move the pointer outside the workspace. Wait for any hover indicator to disappear.
2. Inspect columns 690–692 at rows 500, 800 and 1100 with a pixel inspector.
3. Verify one gray column between white surfaces. Compare row 500 with the samples above.
4. Open Options. Clear Split divider lines. Close the menu and move the pointer away.
5. Inspect the same three rows. Reject a remaining gray rule, a double border or a gap between the panes.
6. Drag the invisible divider from (691,800) to (731,800). Move the pointer away again.
7. Verify Editor gains 40 pixels and Preview loses 40. Keep both bodies visible.
8. Check columns 690–692 and 730–732 at the three rows. Reject a persistent line at either position.
9. Enable Split divider lines again. Verify one gray rule at x 731 and none at x 691.
10. Confirm the divider ends above Terminal. Reject a line through the Terminal body.

### Edge drawings

The [toggle source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/dock/tab_panel.rs#L317-L344) selects each drawing by physical edge and open state.
The ranges below include both endpoints. They measure dark pixels below gray level 175 in the original image.
They describe the painted marks only. The accessible button can be larger.

| Control | Dark columns | Dark rows | Open dock drawing | Added arrow when collapsed |
| --- | --- | --- | --- | --- |
| PanelLeft | 488–497 | 187–196 | Rounded square with a narrow left compartment | PanelLeftOpen points right |
| PanelRight | 918–927 | 187–196 | Rounded square with a narrow right compartment | PanelRightOpen points left |
| PanelBottom | 489–498 | 1220–1229 | Rounded square with a shallow bottom compartment | PanelBottomOpen points up |

1. Reopen a fresh Dock. Compare all three ten-pixel drawings with the table.
2. Verify each compartment faces its dock. Reject a mirrored drawing, a solid square or an arrow on an expanded dock.
3. Click each toggle separately. Check the arrow in the larger compartment. Click again before testing the next edge.
4. Open Options and clear Dock toggle buttons. Inspect all three former locations after the menu closes.
5. Verify no toggle drawing remains. Keep the five Ellipsis menus and the five active bodies.
6. Enable Dock toggle buttons again. Compare the three restored drawings with the original image.
