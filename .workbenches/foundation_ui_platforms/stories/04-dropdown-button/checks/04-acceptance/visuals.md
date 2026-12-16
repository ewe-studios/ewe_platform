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
The centers align near x 698. The first two frames each end 80 pixels above the next frame.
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
Reject missing or extra items in every menu. Use [all command results](gallery.feature) in both modes.

The desktop checks use a one pixel allowance for rounding. Compare positions relative to the first frame inside the host shell.
Review these details manually until the driver can measure them.

- Compare absolute window offsets, text ink, font weights, type sizes, exact colors and caret opacity.
- Compare corner radii, seams, focus rings, shadow changes, ghost hover paint and spinner rotation.
- Inspect popup anchoring, unknown extra children, clipping, wrapping and scroll reach at narrow widths.
- Inspect dark mode separately. The reference folder has no dark or open menu capture for this story.
