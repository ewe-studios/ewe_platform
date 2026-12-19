# Collapsible visual checks

Use the [original light image](../../../../design/explorer-review/reference/light/16-collapsible.jpg) at 1141 × 1399 pixels.
Read coordinates from the upper left. The first coordinate increases rightward. The second increases downward.
Image coordinates below are approximate pixel readings. Allow one pixel for rounded edges in layout comparisons.
The image ends before Nested and Profile. No dark image exists for this story.

## Common measurements

The white content pane begins at x 255. The heading Collapsible begins near (271, 60) in large bold black text.
The muted line at (271, 100) reads “An interactive element that expands/collapses.”
A horizontal divider crosses y 135. Section headings and descriptions align at x 271.
Compare the exact seven heading and description pairs in the [gallery table](../../features/03-story.md#scenarios).
Each visible frame extends from x 271 to 1125. The centered example extends from x 518 to 878.
This leaves 247 pixels on each side and about 17 pixels above and below.
Reject full-width examples, unequal margins, missing frames, extra sections, reordered sections and clipped content.

## Common source rules

The [section renderer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L391-L444) places a medium heading above an extra-small muted description.
It uses gap_1 between them, a rounded outline, centered content and hidden horizontal overflow.
The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L201-L600) gives each example 360 logical pixels.
The stack uses gap_6 and each section uses mb_6.
Spacing names indicate Kit style steps. At the reference scale one step spans four logical pixels.
Use the light theme's white background, dark text, muted gray secondary text and thin pale gray outlines throughout.
Use theme colors for dark mode. Keep the same order and proportions.
Each section below inherits these rules. Reject wrapped labels, unintended clipping and horizontal scrollbars.

## Basic

[Light image](../../../../design/explorer-review/reference/light/16-collapsible.jpg) · Heading y 155, description y 178, frame y 203–308.
The title begins near (522, 227). The ghost ChevronsUpDown control centers near (864, 231).
The Status row spans y 251–292. Shipped is a small green tag with white text on the right.

Kit uses a small semibold “Order #4189”, four logical pixels of horizontal inset and a 16-pixel minimum gap.
The tooltip reads “Toggle details”. Keep eight logical pixels between rows.
Use a one-pixel rounded border and 12 horizontal and eight vertical pixels of padding.
Status uses muted text over the muted background at 30 percent opacity.
Expansion adds exactly two stacked bordered rows below Status. Align each medium title above its muted value without a gap.
Show Shipping address above “100 Market St, San Francisco”, then Items above “2x Studio Headphones”.
Closing hides both rows. Reject a missing summary or a rotating single arrow.

## Row trigger

[Light image](../../../../design/explorer-review/reference/light/16-collapsible.jpg) · Heading y 360, description y 383, frame y 408–498.
The outlined question spans y 425–482. Its text starts near (535, 448). The arrow centers near (855, 453).

Kit uses small text for “How do I reset my password?” and an extra-small muted ChevronRight.
Center them vertically at opposite ends with at least eight logical pixels between them.
The full row opens the answer. ChevronDown replaces ChevronRight.
Use 12 logical pixels of top padding before this small muted answer. Wrap it inside the outline.

> Click the Forgot Password link on the sign in page, and we will send you an email with instructions to create a new one.

Reject an arrow-only target or a truncated answer.

## Bottom trigger

[Light image](../../../../design/explorer-review/reference/light/16-collapsible.jpg) · Heading y 551, description y 573, frame y 598–754.
“3 days remaining in cycle” starts near (518, 620). Billing occupies x 833–878 at y 615–635.
The outlined card spans y 647–738. The summary runs from (535, 664) to (861, 721).
The dark fill covers 270 of 300 pixels on the pale track at (548, 704), height eight.
The round button measures about 20 × 20 and centers near (698, 740).

Kit places the small cycle label opposite an extra-small outlined Billing button.
Place “$18.08 / $20” opposite “$200” in medium weight, eight logical pixels above the 90 percent bar.
Use the Basic row padding with a muted background at 60 percent opacity.
Center the outlined Toggle details button horizontally. Its bottom extends 12 logical pixels below the card.
ChevronDown becomes ChevronUp. Keep 12 logical pixels before the breakdown and eight between rows.
Use extra-small medium text. Align muted labels left and values right.
Show Requests $210.84, Active CPU $21.95, Events $21.20 and Storage $20.45 in order.
Reject expansion from Billing, a detached button or an extra charge.

## Settings

[Light image](../../../../design/explorer-review/reference/light/16-collapsible.jpg) · Heading y 807, description y 829, frame y 854–1030.
The outlined trigger spans y 871–903. The leading arrow centers near (628, 887). Notification settings begins near x 644.
The rounded checkbox group spans y 911–1014. Separators cross y 945 and 979.
Square boxes span x 531–547. Their centers lie at y 929, 963 and 997. Labels start at x 555.

Kit uses a full-width outlined button with a leading muted chevron and an eight-pixel gap before the group.
The source requests start justification. The image shows a centered icon and label pair. Compare the image for placement.
Use a one-pixel outline and separators, 12 logical pixels of horizontal padding and eight of vertical padding.
Use normal dark labels. Push notifications starts checked with a white tick on black.
Email notifications and SMS notifications start clear with gray outlines.
ChevronDown becomes ChevronRight on close. Reject switches, extra options, active hidden checkboxes and lost selections.

## Row actions

[Light image](../../../../design/explorer-review/reference/light/16-collapsible.jpg) · Heading y 1083, description y 1105, frame y 1130–1317.
The inner outline spans y 1147–1301. The header centers near y 1175.
The chevron, API Keys label and Plus start near x 537, 555 and 847.
Rows center near y 1210, 1241 and 1272. Tiles start at x 535, names at 563 and masks at 651.
Ellipsis centers near x 851 on every row.

Kit uses a small medium title with a leading ChevronDown. The separate ghost Plus has the tooltip “Add key”.
Allow 12 logical pixels before the rows and eight between rows and columns.
Each green Asterisk sits in a muted rounded 20-pixel square.
Use an 80-pixel name column and extra-small text. Give the mask the remaining width.
Use muted rounded mask backgrounds, eight horizontal and two vertical pixels of padding. Clip overflow inside the mask.
Each ghost Ellipsis has the tooltip “More”. Keep these pairs in order.

| Name | Mask |
| --- | --- |
| Production | PRDK230454*242SDIFPPL |
| Development | DUILO30454*242SDIFUIP |
| Staging | IPPODAS230454*242SDI |

Reject missing or extra rows, cropped masks at reference width, a menu or disclosure changes from either action.
Closing hides the rows and keeps Plus beside the right-pointing chevron and title.

## Nested

[Light image boundary](../../../../design/explorer-review/reference/light/16-collapsible.jpg) · Below Row actions, outside the image. No measured coordinates.
Kit uses a centered 360-pixel outline. Rows touch vertically and stand 28 logical pixels high.
Use eight pixels of horizontal padding and eight between items. Use small text and muted extra-small icons.
Round hovered rows and use the accent background. Indent each level by 12 pixels.
Show ChevronDown, FolderOpen and components. Below it show ChevronRight, Folder and ui, then File and login_form.rs.
File and main.rs return to root alignment. Reserve 12 pixels before each file icon for the absent chevron.
Opening ui adds button.rs, card.rs and dialog.rs before login_form.rs, each with File.
Reject a shifted root, missing file, visible hidden descendant or changed child state after reopening components.

### Check the nested rows manually

Use the [folder and file definitions](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L92-L199).
The [default theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json#L13) selects neutral-100 in light mode and neutral-800 in dark mode.
The [neutral palette](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json#L325-L400) gives the exact colors.
The [default radius](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/mod.rs#L811) is six logical pixels.

1. Open Collapsible in Default Light. Scroll to Nested. Open ui and leave components open.
2. Compare the row starts, icon starts and label starts separately. Use components as the origin for each column.
3. Expect offsets of 0, 12, 24, 24, 24, 12 and 0 logical pixels in display order.
4. Move across each row from its icon through its label to the blank area near the right edge.
5. Check that one rounded fill spans the current row only. Expect #F5F5F5 with four six-pixel corners.
6. Check the exposed indentation strips. They retain the group background. No accent crosses a corner or row boundary.
7. Move from button.rs to card.rs. Check that button.rs clears immediately and both folders remain open.
8. Move to the Nested heading. All rows must clear. Check that all seven names and icons remain aligned.
9. Repeat in Default Dark. Expect #262626 on the hovered row only.
10. Record the mode, theme, hovered name and any incorrect edge in the comparison report.

The driver checks centered pointer positions and painted row rectangles. Inspect edge hit testing and final clipping manually.
A painted rectangle alone cannot prove that another layer leaves all four corners visible.

## Profile

[Light image boundary](../../../../design/explorer-review/reference/light/16-collapsible.jpg) · Last section, outside the image. No measured coordinates.
Kit uses a centered 360-pixel outline. Align the extra-small JL avatar and small medium @huacnlee on the left.
Jason Lee supplies the initials. Keep the muted ChevronDown at the right edge.
Center row items vertically with eight logical pixels between them. Leave 12 pixels before the open details.
Use eight pixels between rows. Each row has a muted extra-small icon and label followed by a medium-weight extra-small value.
Show Inbox with Last activity and “2 hours ago”, Calendar with Online since and “Today, 9:00 AM”, then Globe with Location and “Hong Kong”.
Reject an extra full name, a missing field or a hidden identity after collapse. ChevronRight replaces ChevronDown.

## Manual comparisons

The desktop checks compare named geometry, text, state and image source keys.
Inspect actual icon strokes, tooltip placement, font family, weight, size, line wrapping and antialiasing separately.
Check border colors, thickness, corner radii, fills, opacity, separator positions, avatar tint and mask clipping visually.
Check absolute window anchors, page margins, exact text baselines, scroll reachability, additional unnamed elements and dark colors separately.
The desktop fixture extends the height to reach all examples. It compares the first five frames relative to Basic.
The image cannot establish expanded content geometry, Nested or Profile coordinates, or dark colors. Use the source rules for those checks.
