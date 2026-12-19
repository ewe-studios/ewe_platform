# Empty visual checks

## Measured light image

Use [Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg), 1141 by 1399 pixels.
Measure from the top left. Coordinates below describe approximate image pixels. Each rectangle lists left, top, width and height.
The rail ends at horizontal position 254. Frame columns run from 271 through 1124 inclusive.
The outer horizontal borders occupy rows 203 and 524, 616 and 864, then 956 and 1245.
The Avatar frame begins at row 1337. Its bottom edge lies outside this image.
The Refresh arrow paints dark pixels in columns 662 through 675. The first dark letter starts at 686.
These ink coordinates differ from the layout boxes because glyphs include blank margins.
Empty starts near (271, 60). Its introduction starts near (271, 99) and reads “Compose empty states with icons, avatars, actions, and custom content.”
A line separates the header at height 135. The footer starts at 1370.
Only the first three examples and the Avatar introduction appear here. Later links identify the same page only.

## Source dimensions for every section

Use [EmptyStory](../../research/01-source.md) and the [cases](../../features/03-story.md#scenarios) in both modes.
A root unit equals the root font size. These dimensions come from Kit code.
Stack nine outlined, rounded groups at full width. Leave one root unit between groups plus 1.5 units below each group.
Align each medium-weight heading and extra-small muted introduction left with a quarter-unit gap.
Hide horizontal overflow at the group edge. Reject clipped text and horizontal scrolling.

Center each panel vertically and horizontally. Use 1.5 units of inner padding and one unit between header, content and extra children.
Limit header and content width to 24 units. Separate header parts by half a unit. Leave another half unit below media.
Use small medium-weight foreground titles. Wrap small muted descriptions at 1.625 times their font size.
Use a ten-sixteenths unit gap in content unless specified below.
Icon tiles have two-unit sides, rounded corners, muted fill and a centered foreground glyph.
Keep the normal surface and no inner border unless the section specifies another treatment.
Reject extra sections, missing parts, swapped order, wrong colors, shifted centers and incorrect proportions.

## 1. Default

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “A named header, multiple actions, and an extra child below the content. Actions update this example.”

Image pixels. Heading top 155, introduction 179, frame (271, 203, 854, 322).
Folder tile (682, 258, 32, 32) centers above “No projects yet” at height 313.
“You haven't created any projects yet. Get started by creating your first project.” wraps after “by”.
Create project (579, 399, 115, 32) precedes outlined Import sample (702, 399, 115, 32).
Underline Learn more below them at height 454.
Source. Reserve at least 18 units of height. Wrap the centered action row with a half-unit gap.
Replace the header, buttons and link with a one-unit Folder and Untitled project or Starter project.
Leave half a unit between them. Center outlined Reset example one unit below. Reset restores all initial parts.

## 2. Outline

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “Add a border through Styled; the component already supplies the dashed treatment.”

Image pixels. Heading top 569, introduction 592, frame (271, 616, 854, 249).
Inset panel (288, 633, 820, 215). Center HardDrive (682, 658, 32, 32) above “Cloud storage is empty”.
“Upload files to your cloud storage to access them anywhere.” wraps before “anywhere.”
Small outlined Upload files… sits at (646, 799, 104, 24).
Source. Use a one-pixel dashed theme border inside the solid group frame. Reject a second solid line.
Open Upload files over the unchanged panel. Check the exact dialog text below.

## 3. Background

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “A semantic background can blend an empty state into its surrounding surface.”

Image pixels. Heading top 909, introduction 932, frame (271, 956, 854, 290).
Muted panel (288, 973, 820, 256). Bell (682, 1026, 32, 32) sits above “No notifications”.
“You're all caught up. New notifications will appear here.” stays on one line at this width.
RotateCw precedes Refresh inside the outlined button (650, 1144, 96, 32).
Source. Use at least 16 units of height and muted fill at 30 percent opacity.
Show “No new notifications” separately. Reject a changed title.

## 4. Avatar

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “Default media keeps the Avatar component's own size and appearance.”

Image pixels. Heading top 1290, introduction 1314, frame top 1337. The portrait lies below the crop.
Source. Center Alex Morgan at 48 by 48 pixels without an icon tile.
Place “Alex is offline” above “You can leave a message for Alex to read when they're back.”
Center small Leave a message… below. Message Alex overlays the unchanged panel.

## 5. Avatar group

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “Compose AvatarGroup inside the same media slot; no new Empty variant is needed.”

Source only. Center three 48-pixel portraits in order, Alex Morgan, Taylor Lee and Sam Chen.
Overlap each by 30 percent with earlier portraits above later portraits. Reject a fourth portrait or count.
Show “No team members” above “Invite your team to collaborate on this project.”
Put Plus before the small Invite members… label. Invite members opens without adding a member.

## 6. Search

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “The parent owns search state. Clear the query or search for Design, Website, or Mobile to show results.”

Source only. Stack the clearable Search projects… field and results one unit apart. Prefix the field with one-unit Search.
Reserve at least 12 units of height below. Archive shows “No projects found” without media.
Show “Try a different search or clear the query to see all projects.” above outlined Clear search.
Clearing restores focus and rows Design system, Website and Mobile app. Reject Next and stale rows.
Use half-unit row gaps, three-quarter-unit padding and a one-unit Folder half a unit before each name.
Only Website matches wEb.

## 7. Custom content

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “An existing Input can live in EmptyContent, with rich supporting content beneath it.”

Source only. Omit media. Center “Looking for a project?” above “The page you're looking for doesn't exist. Try searching for another page.”
Place clearable Search pages… below with a one-unit Search prefix. Enter guide without changing Archive.
Center “Need help?” and “Read the documentation” beneath it. Allow wrapping with a quarter-unit gap.
Both this link and Learn more request `https://gpui-kit.com/docs/getting-started`.

## 8. Constrained layout

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “Refine each named slot independently. Long text wraps in this compact, leading-aligned panel.”

Source only. Center a full-width wrapper capped at 20 units. Use a one-pixel dashed theme border and one-unit padding.
Align Inbox, 还没有共享文件, the description and small outlined 添加文件… to the same left edge.
Wrap “将文件添加到此项目后，团队成员就能在这里查看、讨论和继续编辑。较长的说明也应该完整显示。” above the button.
Reject ellipses or overlap. Dismiss 添加文件 without adding a file.

## 9. Minimal

[Kit light](../../../../design/explorer-review/reference/light/29-empty.jpg) · Introduction “Media and content slots are optional.”

Source only. Center “No recent activity” above “New activity will appear here.”
Use the header gap alone. Reject media, blank media space, content, links, actions or a second message.

## Dialog text

- Upload files says "Connect your file picker to this action to choose files for upload."
- Message Alex says "Your message composer can open here while the empty state stays in the background."
- Invite members says "Your invitation form can compose the existing Input and Button components here."
- the dialog title reads 添加文件 and the message reads 选择要与团队共享的文件。

## Checks that still need manual review

Compare the first three panels with the image. Verify font face, weight, line height, color, radius and actual glyph strokes.
Check the dashed pattern, background opacity, exact line breaks, portrait stacking and horizontal clipping.
Check both placeholders, the page clear affordance, link underline and complete absence of unexpected unnamed children.
Inspect actual focus paint, overlay placement and animation. Check narrow wrapping and dark colors separately.
No lower or dark Kit image establishes pixel coordinates for those states. Record these gaps with each comparison.


## Check icon placement in both modes

Use the [Kit story](../../research/01-source.md) at a root font size of 16 pixels.
Read the spacing from the Kit [button](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L853-L875),
[icon](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/icon.rs),
[input](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/input.rs#L841-L845)
and [sizing](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sizing.rs) definitions.
Measure from each container's left edge to the icon box. Measure the gap from that box to the text box.
All dimensions below use layout pixels. Allow one pixel for rounding. Reject any part outside its container.

| Container | Icon | Side | Left inset | Gap before text |
| --- | --- | ---: | ---: | ---: |
| Centered project row after Create project or Import sample | Folder | 16 | 0 | 8 |
| Refresh | RotateCw | 16 | 11 | 8 |
| Invite members… | Plus | 14 | 9 | 4 |
| Search projects… and Search pages… | Search | 16 | 11 | 6 |
| Each matching project row | Folder | 16 | 12 | 8 |

1. Open Empty in light mode at 1141 by 1399 pixels. Compare Refresh with the original image at actual size.
2. Check that the arrow turns clockwise. Reject a blank icon, a clipped stroke or a label touching the arrow.
3. Choose Create project, then Reset example and Import sample. Inspect both centered Folder rows.
4. Scroll to Avatar group. Verify three overlapping portraits. Check the small Plus inside Invite members… before the label.
5. Scroll to Search. Clear Archive. Check the Search projects… placeholder and the visible focus ring.
6. Check that each Folder stays inside its row. Leave eight pixels between adjacent rows.
7. Type wEb. Verify one Folder beside Website. Type Archive after clearing. Verify no row icons remain.
8. Inspect Search pages… before typing. Enter guide, then use the clear affordance. Confirm that Search pages… returns and Archive remains.
9. Compare each painted icon with its source shape. Verify vertical centering and unclipped strokes at normal and narrow widths.
10. Repeat in signed Server mode. Record each failed section, state and capture. Only Refresh has direct image evidence among these prefixes.

The desktop checks read named layout boxes. Button labels use the `-label` suffix and editable text areas use `-text`.
Project rows use `-row`. Missing boxes fail the check. These names describe the proposed test targets.
The desktop bounds cannot establish glyph ink, the visible caret or placeholder paint. Use steps 1 through 10 for those checks.
