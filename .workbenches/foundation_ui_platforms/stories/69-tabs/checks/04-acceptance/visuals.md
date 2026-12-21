# Tabs visual comparison

## Reading the evidence

Both original light captures measure 1141 × 1399 pixels. Coordinates below estimate screenshot pixels from the top left.
Ranges give outer edges. Exclude the right and bottom endpoints. Allow for antialiasing at an edge. Compare at the same scale.
The [first view](../../../../design/explorer-review/reference/light/75-tabs.jpg) shows the toolbar.
The [second view](../../../../design/explorer-review/reference/light/75-tabs-page2.jpg) moves the examples up about 86 pixels.
The page header stays fixed. Use the first view unless a section specifies the second view.

### Source dimensions

[TabsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L154-L484)
uses full width and `gap_3` between children.
[Section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L432-L445)
centers children with wrapping and `gap_4`. These names refer to spacing steps.
The first bar uses a one-unit top border and `mx_1` around each icon group.
Folder uses a one-unit theme border, large corner radius, hidden overflow and a `h_20` active-color body.
Dynamic uses `px_2` horizontal padding. Filling Space gives each child one equal flexible share.
The source caps each tab at Unlimited, 60px, 90px, 120px or 160px. Here px means logical pixels.
These source settings do not define the screenshot coordinates.

## Shared measured frame

The main pane starts at x254. Leave about 16 pixels at both sides.
The title Tabs starts at x271, y61 in bold black type about 24 pixels high.
The gray page description starts at y100. Match all three descriptions in [case 16](../../features/03-story.md#scenarios) exactly.
The horizontal divider sits at y135.
In [view 1](../../../../design/explorer-review/reference/light/75-tabs.jpg), place one joined white toolbar at x799–1125, y152–176.
Use thin pale borders and dividers at x903 and x1056. Center the dark labels in this order.
`Size: Medium`, `Max width: Unlimited`, `Options`. Keep the menus closed.
Reject extra rows, Reset, Overview, Details, selection counters and permanently expanded choices.

Apply these measurements to every section below.
Use white cards at x271–1125 with a thin pale gray border, rounded corners near 8 pixels and 16 pixels of inner space.
Bars span x288–1108. Align regular gray headings near x271 at about 16 pixels.
Leave about 40 pixels from each card bottom to the next heading ink.
Use about 14 pixels for centered single-line tab captions and 12 for muted descriptions.
Keep strips on one line. Reject missing, repeated, extra or reordered items, wrapped captions and misplaced actions.
Reject wrong card width, unequal outside margins, vertical drift or a marker on the wrong item.
At narrower widths inspect horizontal overflow. Never remove the suffix controls or substitute another row.

### 1. [Tabs](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Heading y192, card y220–287, pale gray bar y237–270 with thin horizontal rules.
Center ArrowLeft and ArrowRight at x302 and x322. Follow with the base sequence below.
Account, Profile, Documents, Mail, Appearance, Settings, About, License.
Account occupies a white x336–415 tab with thin side borders. Dim Profile. Use dark gray for other captions.
Leave free space after License. Place Inbox and Ellipsis at x1074 and x1094 on the same center line.
When enabled, put the More caret before Inbox. Do not replace Ellipsis or show a default caret.

### 2. [Underline Tabs](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Heading y327, card y355–425, text centered near y389. Use the base sequence with enabled Profile and no icons.
Use about 16 pixels between captions. Draw a pale baseline across the bar at y407.
Account has a dark 54 × 2 rule at x288–342, y406–408. Reject a full-width active rule or filled tab.
Select Documents and check that only its caption has the dark rule.

### 3. [Pill Tabs](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Heading y465, card y493–559, row y510–542.
Use the base sequence with Documents & Files in third place. No icons.
Account has white text on a near-black 78 × 32 capsule at x288–366. Other captions sit on white without outlines.
Dim Profile. Leave about 28 pixels between ordinary caption edges.
Reject a clipped third caption at this width. At 60px check the trailing ellipsis and absence of a close icon.

### 4. [Outline Tabs](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Heading y599, card y627–693, row y644–676.
Use the Pill sequence, no icons and a dim Profile. Give all eight white capsules thin borders and about 12 pixels between capsules.
The 80 × 32 Account capsule spans x288–368. Its dark border is one pixel wide on all sides.
Leave the center transparent over white. Use pale gray borders around the rest. License ends near x1045.
Reject filled selection or a missing outline. Check the same 60px truncation as Pill.

### 5. [Segmented Tabs](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Heading y733, card y761–827, rounded pale gray track y778–810.
Center Bot, Calendar and Map near x307, x339 and x371. Show only icons in those positions.
Bot sits on a raised white rounded tile near x292–322, y782–806.
Follow with Appearance, Settings, About and License in dark gray, about 26 pixels between captions.
Leave the track empty after License. Reject seven stretched shares, text replacing icons or an eighth segment.

### 6. [Folder Tabs](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Heading y867, card y895–1047. The inner rounded frame spans x288–1108, y912–1030. Its vertical edges occupy columns 288 and 1107.
Use the base sequence with enabled Profile. Put a small Close after every label, about 10 pixels from the text.
Use faint vertical dividers between inactive tabs on the gray header.
White Account at x297–399 joins the blank white body at y949. Keep the white body at y949–1029. The bottom border occupies row 1029.
Clip License near x1079 and keep Plus centered at x1093. Scroll to check the final Close.
Reject a second line, missing body, detached active folder or Plus that scrolls out of view.

### 7. [Dynamic Tabs](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Heading y1087, description y1110–1134 on two lines. Break after “a tab” before “onto another”.
Card y1149–1263. Center the joined white outlined Add Tab and Remove Last group at x612–783, y1166–1198.
Leave 16 pixels before the pale rounded track at y1214–1246.
Place Tab 0, Tab 1 and Tab 2 at the left in approximately 119-pixel slots.
Center BookOpen, caption and Close near x307, x348 and x392 in the first slot.
Repeat the spacing for each slot. Tab 0 uses a raised white tile inset about four pixels.
Keep unused space on the right. Reject stretched slots, a More caret or icons left behind after a drag.
Add until overflow and check that the new active tab scrolls into view.

### 8. [Filling Space](../../../../design/explorer-review/reference/light/75-tabs-page2.jpg)

Use view 2. Heading y1217, one-line description y1240 and card y1264–1330.
The rounded pale gray track spans y1281–1313. Inset its contents about four pixels.
Center About near x495 and Profile near x901. Give each about 406 pixels.
About starts on a raised white tile at x292–697, y1285–1309. Profile uses dark gray text.
Use no icons, separate borders or More caret. With Unlimited, reject unequal growth, overlap, leftover space or off-center text.

## Check the active treatment

[Kit active styles](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tab/tab.rs#L292-L326)
define a two-unit bottom rule, a solid Pill and a transparent Outline with four one-unit borders.
The [folder path](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tab/tab.rs#L449-L496)
curves outward into the body. The rectangle data cannot show this path.

Repeat these steps locally and through the in-process server. Record each mode, capture and mismatch separately.

1. Open Tabs in English with the default light theme. Set Medium and Unlimited. Leave More menu off.
2. Match the first view at 1141 × 1399 pixels. Move the pointer away from the tabs.
3. Capture Account selected. Enlarge the image without smoothing. Compare the same coordinates in both images.
4. Inspect rows 406 and 407. Only Underline has a dark stripe. Its baseline continues in pale gray after x342.
5. Inspect the Pill at y526. Check the dark interior, white caption and fully rounded ends.
6. Inspect y542 just below the Pill. Reject a separate stripe, even when the capsule also appears.
7. Inspect the Outline at x288 and x367 near y660. Check the dark sides and white interior.
8. Check the top and bottom edges at x328, y644 and y675. Reject a dark or tinted center.
9. Trace both Folder sides from y925 to y949. Check the rounded shoulders and outward curves at the bottom.
10. Follow the white area from Account into the body. Reject a gap, straight lower corners or a line across the join.
11. Select Documents in Underline. Wait for motion to stop. Move the pointer away and capture again.
12. Check that the rule moves under Documents. Check the dark Pill and transparent Outline around Documents & Files.
13. Check that the curved Folder edge moves to Documents. Reject any remaining active shape on Account.
14. Reopen the example. Scroll to view 2. Verify the white About tile on the left and Profile on the right.

The automated checks compare Account paint at Medium. They allow one logical pixel for rounding dimensions.
The frame check covers the outer folder border and body height. Inspect the path and the visible join separately.

## Remaining manual checks

The driver measures named bounds, state and painted rectangles. It cannot identify vector paths from bounds.
Compare ArrowLeft, ArrowRight, Inbox, Ellipsis, Bot, Calendar, Map, Plus, Close and BookOpen shapes manually.
Inspect actual text centering, font weight, line breaks, ellipsis paint, clipping, fills, disabled contrast, borders, radii, shadows and underline movement.
Measure the outer cards, fixed header, toolbar dividers, folder body, pinned Plus and scroll edges in matching captures.
Check popup artwork, check marks and extra unnamed items. Compare both delivery modes separately.
Neither image shows dark mode, open menus, narrow layouts, drag feedback, focus rings or later selections.
Record interaction evidence separately. Keep dark comparison open until a matching Kit capture exists.
