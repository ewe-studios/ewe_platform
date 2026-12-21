# Menu visual checks

## Measurement basis

[Original Kit light image](../../../../design/explorer-review/reference/light/43-menu.jpg) measures 1141 × 1399 pixels.
Coordinates start at the upper left. Boxes give approximate left, top, width and height in screenshot pixels.
Text ranges give visible ink, separate from line height. Compression changes edge colors.
Compare relative positions from the page title when the host frame differs.

The white detail pane starts after the divider at x 254. Its content spans x 271 to 1124.
The bold near-black “Menu” starts at x 272, y 62. Muted “Popup menu and context menu” starts at x 272, y 100.
A thin rule crosses the pane at y 135.
Each medium gray heading and smaller gray description starts at x 272.
All three white frames have rounded corners and thin solid light gray outlines.
Reject shifted headings, clipped text, extra sections and horizontal spill.

[Section source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L387-L445)
sets medium headings, extra-small muted descriptions, centered wrapping content and hidden horizontal overflow.
[Menu source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L113-L515)
sets a 400-pixel minimum page height and a 640-pixel maximum inner width.
These dimensions apply to content, not the frames.
The following open states come from source. The image shows only closed controls.

## Popup Menu

[Light image](../../../../design/explorer-review/reference/light/43-menu.jpg) · heading y 156–170 · description y 179–189.

“Supports actions, links, checks, icons, destructive items, custom rows, and nested menus.”

The frame measures (271, 203, 854, 66). Edit measures (584, 220, 47, 32).
Destructive Actions measures (647, 220, 149, 32).
Both white buttons have rounded pale outlines, centered dark text and no icon.
Keep the 16-pixel gap and 17-pixel vertical margins. Empty feedback follows the second button.
Reject an initial message, merged triggers, equal widths or wrapping at this width.

Source sets minimum widths of 250 pixels for Edit and 220 for Destructive Actions.
Each line below gives a group. Separate consecutive groups with one rule.

- About with muted trailing ExternalLink.
- Handle Click.
- Copy, Cut, Paste without icons.
- Check Side None. Toggle to Some(Left), Some(Right), then None. Move both checks together.
- Search and Search (medium icon) with small and larger leading Search icons.
- Custom Element above extra-small muted “This is sub-title”. Custom Element beside extra-small muted “checked”. Info precedes Custom beside small muted “element”.
- Disabled Item.
- Links. Show Github before GPUI Component, a separator, GPUI Kit and Zed.
- Other Links. Show Crates, Rust Docs, a separator and Nested. Nested shows Docs.rs, a separator and Deeper. Deeper shows GPUI Kit.

Submenu arrows point right in English and left in right-to-left layouts. Links end with muted ExternalLink.
Destructive Actions shows Copy and Search with matching icons, plain Rename, a separator, Close, Delete and Delete Permanently.
Close uses Close. Both Delete rows use Delete. The final three have danger status. Close and Delete use the danger color.
[Delete Permanently uses muted text and icon color](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/menu/popup_menu.rs#L1695-L1703).
Reject clipped submenus, misplaced marks, extra commands and activation of either disabled row.

## Context Menu

[Light image](../../../../design/explorer-review/reference/light/43-menu.jpg) · heading y 321–332 · description y 344–354.

“Different regions can provide their own right-click actions.”

Frame (271, 368, 854, 311). Center three white regions with about 107 pixels on each side and 17 above and below.
Use rounded dashed light gray borders and centered dark regular text without icons.

| Region box | Text | Ink height range |
| --- | --- | --- |
| (378, 385, 640, 85) | Right click to open ContextMenu | 409–424 |
| First region, smaller gray hint | You can right click anywhere in this area to open the context menu. | 435–448 |
| (378, 486, 640, 80) | Here is another area with context menu. | 519–531 |
| (378, 582, 640, 80) | ContextMenu area 1 | 616–627 |

Source sets a two-pixel dashed border, padding level four, minimum height level twenty and gap level four.
Reject gaps other than 16 screenshot pixels, swapped labels, missing hint, fourth region or cropped text.
The first right-click opens About without ExternalLink, Cut, Copy, Paste, This is a label, Check Side, Settings and Search All.
Separate About, clipboard commands, label with check, Settings and Search All. The [Kit renderer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/menu/popup_menu.rs#L1806-L1807)
omits the trailing separator after Search All.
Settings shows Info 0, separator, Item 1, Item 2, separator and More.
More shows More Item 1, More Item 2, separator and Even More.
Even More shows Deep Item 1, Deep Item 2, separator and Deepest.
Deepest shows Leaf 1 and Leaf 2. Each new level must paint above earlier menus.
Both lower regions show only About with trailing ExternalLink, a separator and Item 1.

## Scrollable

[Light image](../../../../design/explorer-review/reference/light/43-menu.jpg) · heading y 731–742 · description y 754–764.

“Long menus constrain their height while short menus stay compact.”

Frame (271, 778, 854, 66). Scrollable Menu (100 items) measures (494, 795, 203, 32).
Scrollable Menu (5 items) measures (713, 795, 188, 32).
Center the pair with a 16-pixel gap and 17-pixel vertical margins.
Use centered dark text, white fills, thin pale rounded outlines and no icons.
Reject a reversed pair, unequal heights or a second line here.

Source sets a top-right anchor, minimum width 100 pixels and maximum height 300 pixels for both menus.
Both begin with “Total 100 items”. The long menu scrolls internally through positions 0 to 99.
Insert a rule before each multiple of five. Use Item followed by the number except at 9, 19 through 99.
These rows use More and the number with a submenu arrow. Each offers Item followed by its number and “copy” or “duplicate”.
The compact menu shows Item 0 through Item 4 together. Reject extra rows, rules, arrows, clipping and unused long-menu height.

## Evidence still required

Inspect font family, weight, size, antialiasing, exact colors, rounded corners, dashed strokes, button outlines and painted icon tint manually.
Inspect clipping, narrow wrapping, right-to-left arrows, dark colors, submenu stacking and focus highlights separately.
Compare absolute shell positions against the original image. The desktop checks use relative geometry and allow two pixels for rounding.
Named rows cannot exclude unrelated unnamed paint. Check for stray text, unregistered icons and extra regions visually.
A report cannot establish exact action counts or prove that no external deletion occurred.

## Edge and clipping review

The original image includes both border pixels in each range.
At x 1000 the frame edges occur at y 203–268, 368–678 and 778–843.
These ranges give heights of 66, 311 and 66 pixels.
All frames extend from x 271 through 1124. The open menus have no reference capture.

The [submenu attachment](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/menu/popup_menu.rs#L1634-L1663)
uses a four-pixel window margin on the default backend.
The [Kit placement tests](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/menu/popup_menu.rs#L2176-L2209)
show a four-pixel gap between parent and child menus.
In English, expect the child on the right when it fits. Otherwise expect it on the left.
Align its first row with the opening row when vertical space permits.

### Manual paint check

Repeat these steps in Local and signed Server delivery. Use English and the light theme at 1141 × 1399 pixels.
Geometry checks cannot detect an opaque layer over a label or a clipped glyph inside its measured box.

1. Open Menu. Check that the report after Destructive Actions shows no placeholder or stale command.
2. Right-click the center of the top dashed region. Open Settings, More, Even More and Deepest in order.
3. Capture the window before selecting a leaf. Inspect all four child edges and both leaf labels at actual size.
4. Check that the last submenu covers earlier overlapping panels. Reject any earlier text showing through either leaf.
5. Check the Deepest arrow and the full ink of “Leaf 1” and “Leaf 2”. Reject cropped letters or borders.
6. Select Leaf 2. Expect all menus to close and “You have clicked info: 2” to appear.
7. Open Scrollable Menu (100 items). Move down to More 99. Keep the page and popup stationary.
8. Check the focus highlight, baseline, final digit and arrow. Reject any clipping by the bottom or right edge.
9. Open More 99. Check “Item 99 copy” above “Item 99 duplicate”. Neither row may disappear behind the scrolling panel.
10. Select Item 99 duplicate. Expect all menus to close and “You have clicked info: 99” to appear.
11. Repeat from step 2 near the first region’s right edge. Check each side change against the available space.
12. Save each open-state capture with its mode and viewport. Record the failed edge or obscured text for each mismatch.
