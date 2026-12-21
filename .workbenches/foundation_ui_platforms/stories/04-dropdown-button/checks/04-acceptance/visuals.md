# DropdownButton visual comparison

Use the [original light capture](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) at 1141 × 1399 pixels.
Read positions from the top left. Each rectangle gives left, top, width and height in image pixels.
Text anchors identify visible ink. The compressed image gives approximate colors and edges.
The [Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs) defines interactions.
The image shows the initial state only.

## Measured image anchors

| Area in reading order | Image pixels | Visible content |
| --- | --- | --- |
| [Header](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) | Divider at x 254. Title at 271,61. Description at 271,100. Bottom rule at y 135. | **DropdownButton** above “A button with an attached dropdown menu for additional options.” |
| [Toolbar](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) | 952,152,173,24. Join at x 1057. | Size: Medium followed by Options. |
| [Last action](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) | Label at 271,207. Value at 350,207. | Last action: Nothing yet |
| [Basic split](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) | Heading at 271,251. Frame 271,279,854,66. Button 650,296,95,32. | Export with a down arrow centered near 729,312. |
| [Inner button options](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) | Heading at 271,397. Frame 271,425,854,66. Button 655,442,86,32. | Save with a divider at x 708 and a down arrow near 724,458. |
| [Inherited styling](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) | Heading at 271,543. Frame 271,571,854,58. Label at 648,595. | Open latest with a down arrow near 743,600. The transparent edges have no visible outline. |

Each frame occupies about 96 percent of the content width. The right margin measures 16 pixels.
The centers align near x 698. Each pair of consecutive frames has 80 clear pixel rows between the borders.
The white background continues below the last frame. Reject a fourth section, reset action or extra description.

## Kit dimensions and behavior

The following values use Kit spacing at a 16 pixel base size.
See the [gallery](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L310-L342),
[section and toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L615),
[group box](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/group_box.rs)
and [button](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L740-L887).

- **Header.** Use 16 pixels of padding and a 4 pixel gap. Set the dark title in semibold 24 pixel type.
  Use muted regular 16 pixel text below it. Keep the thin gray rule across the white pane.
  Keep the header above the vertical scroll area. Prevent horizontal overflow.
- **Toolbar.** Align two outlined Small controls to the right. Use dark 14 pixel labels on white.
  Join the controls with one gray border and square inner corners. Show no arrows on these controls.
  Size lists XSmall, Small, Medium and Large in order. Check Medium initially.
  Options lists Disabled, Loading, Selected, Compact and Shadow. Only Shadow starts checked in the default light theme.
  Anchor both menus at the top right. Keep the labels on one line in this view.
- **Last action.** Leave 24 pixels after the toolbar. Use one left aligned row of muted 14 pixel text.
  Keep 4 pixels between label and value. Use no icon, border or fill. Replace only the value after a command.
  Keep the full value visible at this width.
- **All three examples.** Use muted medium weight 16 pixel headings with a 20 pixel line height.
  Leave 12 pixels before each rounded frame. Use a single gray pixel border and 16 pixels of inner padding.
  Center one split button in both directions. Allow the row to wrap and hide horizontal overflow at the frame.
  Keep the two halves together. Keep all labels complete at reference width.
  Use dark 14 pixel text on light surfaces and light text on dark surfaces.
  Round only the outside corners. Put only ChevronDown in each trailing square at 75 percent foreground opacity.
  Reject duplicate arrows, gaps, double seams, extra icons or a label on the arrow.
- **Basic split.** Use a dark primary fill, approximately #171717, with white Export text.
  Use 10 pixels of horizontal label padding per side. Use a 32 pixel square trigger with a 16 pixel icon.
  The arrow opens “Export all rows (.csv)” above “Download report (.pdf)”. Reject nested commands and Search.
- **Inner button options.** Use the same dimensions and padding with a white face, thin gray outline and single divider.
  Hover over Save for “Save the current document”. Loading adds the rotating Loader to Save only.
  Keep the arrow active for “Save as new file…” and “Save as template…” in order.
- **Inherited styling.** Keep the Small ghost button 24 pixels high with 8 pixels of horizontal padding per side.
  Use a 24 pixel square trigger and a 14 pixel icon. Show no resting fill or border.
  Hover over either half to reveal both surfaces. Keep them visible while the menu stays open.
  List “Quarterly Report.gpui” above “Watchlist Layout.gpui”. Escape preserves the previous result.

## Compare the states

Large increases the first two label sizes to 16 pixels and horizontal padding to 12 pixels per side.
Their height stays 32 pixels. Compact reduces Medium padding to 8 pixels per side. Neither setting changes Open latest.
Selected changes both halves of Export and Open latest only. Disabled blocks both halves of all three controls.
Reject misplaced headings, unequal center lines, taller Large controls, a Medium recent control and clipped menus.
Reject missing or extra items in every menu. Use [all command results](../../features/03-story.md#scenarios) in both modes.

The desktop checks use a one pixel allowance for rounding. Compare positions relative to the first frame inside the host shell.
Review these details manually until the driver can measure them.

- Compare absolute window offsets, text ink, font weights, type sizes, exact colors and caret opacity.
- Compare corner radii, seams, focus rings, shadow changes, ghost hover paint and spinner rotation.
- Inspect popup anchoring, unknown extra children, clipping, wrapping and scroll reach at narrow widths.
- Inspect dark mode separately. The reference folder has no dark or open menu capture for this story.

## Check both Shadow changes

The [light image](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) shows closed menus.
An image scan at x 500 finds frame borders at rows 279–344, 425–490 and 571–628, inclusive.
Each frame spans columns 271–1124, inclusive. Export spans 650–744 and rows 296–327.
Save spans 655–740 and rows 442–473. The last arrow center is approximately 743,600.

The [story handler](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L96-L101) changes the global theme flag and refreshes the window.
The [button paint condition](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L736-L739) also requires a variant that enables shadows.
[Only a custom variant can enable them](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L1221-L1227).
None of the three examples uses a custom variant.
The [menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/menu/popup_menu.rs#L1782-L1794) uses a [separate popup shadow](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/styled.rs#L187-L196).

Repeat these steps in Kit, Local and signed Server at the reference size with the default light theme.

1. Choose Save. Verify that Last action reads Saved document.
2. Open Options. Verify that only Shadow has a check mark. Press Escape.
3. Move the pointer to Basic split. Capture all three resting faces.
4. Open the Export arrow. Leave the pointer there. Wait for the popup to stop moving.
5. Capture the popup with its outer edge and the Export arrow visible. Press Escape.
6. Choose Shadow in Options. Reopen Options. Verify that all five items are clear. Press Escape.
7. Repeat steps 3 through 5. Confirm that Last action still reads Saved document.
8. Choose Shadow again. Reopen Options. Confirm that only Shadow has a check mark. Press Escape.
9. Repeat steps 3 through 5. Compare the three resting views and the three open views separately.

Keep the same scale and pointer position. Compare the following source dimensions at a 16 pixel base size.

- Keep each label, seam and arrow fixed. Reject a new halo around any resting button.
- Align the popup right edge with the trigger right edge. Leave 4 pixels below the trigger before the popup face.
- Keep the two commands in place. Keep the popup opaque and its corners rounded.
- Inspect the [shadow layers](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/styled.rs#L61-L77) outside the popup. Keep the one pixel foreground ring at 10 percent opacity.
- Keep two black layers at 10 percent opacity. Their downward offsets are 4 and 2 pixels.
  Their blur radii are 3 and 2 pixels. Their spread radii are −1 and −2 pixels.
  Reject a missing ring, an opaque replacement border or any change in shadow extent between captures.

The desktop reports filled rectangles and borders. It cannot read the shadow layers or the global theme flag.
The three Shadow cases compare face paint, arrow bounds, popup fill, menu placement, check marks and the saved result.
Inspect the theme flag in a debugger after each selection if the check mark could use separate state.
Expect true, false, then true in the theme that the handler installs. Record this separately from the image comparison.
