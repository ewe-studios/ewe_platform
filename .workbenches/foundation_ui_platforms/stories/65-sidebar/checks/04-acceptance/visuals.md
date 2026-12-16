# Sidebar visual comparison

Use the original [light image](../../../../design/explorer-review/reference/light/66-sidebar.jpg), 1141 × 1399 pixels.
Coordinates below are approximate screenshot pixels from the top left. Ranges describe visible edges or named centers.
Compare at the same size. Exclude the outer gallery navigation, toolbar and status bar from the component.
Only the expanded left example has a capture. Other states use the [Kit source](../../research/01-source.md).
Source sizes use logical pixels. Spacing names refer to the Kit scale, with four pixels per unit at this scale.
Use foreground black on white, muted gray secondary text and thin light gray borders in the light example.
Reject extra or missing entries, changes in order, clipping at this size, overlaps, and changes in size or alignment.

## Page and frame

[Page image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured title at (271,61), description at (271,100), rule at y135.
The bold Sidebar title precedes “A composable, themeable and customizable sidebar component.” in smaller gray type.
The outer border spans x271–1124 and y152–1353 inclusive. The measured frame is 854 × 1202 pixels. Leave about 16 pixels on each side and above.
The pale navigation ends at x491. White dashboard content runs from x508 to 1107.
Source uses a full-height horizontal frame with a one-pixel theme border and theme radius.
Keep the navigation 220 pixels wide with a one-pixel inside divider. Clip horizontal overflow.
Let the dashboard fill the remainder with 16 pixels of padding and 16 between major rows.
Reverse the columns for Right Side. Never stack the navigation above the dashboard.

## Company

[Company image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured green tile x292–323, y173–204.
White GalleryVerticalEnd sits in the center. Company Name starts at x332 above Enterprise. ChevronsUpDown centers near (451,189).
Source uses a rounded 32-pixel success tile, 12 outer and 8 inner padding, and 8 between items.
Use small text over extra-small text with 1.25 line height and no gap. Truncate overflow with an ellipsis.
Keep the 16-pixel trailing icon fixed. Do not add a header border.
The menu lists Twitter Inc., Meta Platforms and Google Inc. once each. Selection leaves both header lines unchanged.

## Platform

[Platform image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured muted Platform label starts near (292,235).
The selected Playground row spans x285–477, y258–283. Main icons center near x299, labels start near x314 and carets center near x460.
Show SquareTerminal Playground, Bot Models, BookOpen Documentation and Settings2 Settings at center heights 271, 403, 439 and 475.
Use a downward chevron on Playground and right chevrons on the other three.
The fine vertical guide near x298 separates children. Start child labels at x317 with centers at y301,333,365.
Show red History with an off gray switch at x443–470, then Starred and Settings.
Source uses 28-pixel expanded rows, 8 padding and 8 horizontal gap. Truncate long labels. Scroll the group area vertically.
Use small type and medium weight on the rounded gray active row. The active parent has a white one-pixel border.
Select a child to remove the parent highlight. Keep only one active row.
Each list below replaces the closed state under its own parent. Other open branches can stay open.

| Parent | Children in order |
| --- | --- |
| Models | Genesis, Explorer, Quantum |
| Documentation | Introduction, Get Started, Tutorial, Changelog |
| Settings | General, Team, Billing, Limits |

The first child of each branch uses red_500 and the same extra-small switch state. Dim and disable Quantum.
Playground offers About in its context menu. Each first child has the context label “This is a label”.

## Projects

[Projects image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured small gray Projects label near (292,499), Plus centered near (461,505).
The visible Plus strokes span x457–464 and y501–508. These pixels measure the glyph only.
Follow Platform alignment, spacing, type, truncation and selected styling. No separate group box.
At y535 show Frame, Design Engineering and Bell with one red dot near (468,529).
At y571 show ChartPie, Sales and Marketing and trailing Settings2. At y607 show disabled gray Map and Travel.
Source uses an extra-small ghost Plus with New Project tooltip. Reject a creation prompt and any Research project.
Dynamic Children adds only Child A then Child B under Design Engineering. Neither changes the route.

### Check the Projects action

Repeat these steps locally and through the in-process server. Use English and the light theme.

1. Open Sidebar at 1141 × 1399. Leave Playground selected and expanded. Keep the pointer outside Projects.
2. Compare the header with the [resting image](../../../../design/explorer-review/reference/light/66-sidebar.jpg). Check one dark Plus beside Projects, above Design Engineering.
3. Reject a permanent text button, a filled tile, an extra Plus or a Plus in the footer.
4. Hover over the center of Plus. Wait for the tooltip. Read exactly “New Project” with both capitals.
5. Check that only one tooltip appears. Reject clipped text or a tooltip attached to the Bell.
6. Move to the value 12 under Active projects. Check that the tooltip disappears and Playground stays selected.
7. Select Design Engineering. Click Plus. Check that the heading and breadcrumb still show Design Engineering.
8. Reject a project name field, creation dialog, new project row or change of selection.
9. Save the resting, hover and activation views for each mode. Compare the glyph and painted text manually.

The [source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L605-L612) defines the tooltip. The resting image does not show it.
The driver reads the button center and accessible tooltip label. It cannot verify the painted glyph or tooltip edges.

## Footer

[Footer image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured CircleUser at (300,1320), Jason Lee starts at x316, ChevronsUpDown at x463.
Keep the regular dark name and icons centered vertically on the pale navigation without a dividing rule.
Source uses eight pixels of inner padding and gap. Align the trailing 16-pixel icon to the end.
Keep the footer below the scrolling list at the bottom. Reject a footer immediately below Travel at this height.

## Breadcrumb and collapse

[Path image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured center line y181.
PanelLeftClose centers at x520. A short vertical divider at x543 precedes Breadcrumb at x556, Home at x662 and Playground at x727.
Use small gray text and right chevrons before the dark current item. Append a selected child after its parent.
Source uses 12 between controls and a 16-pixel divider. Keep the path inside the clipped dashboard.
On the right, reverse the control row and space items apart. Use PanelRightClose.
Collapsed controls use PanelLeftOpen or PanelRightOpen. Fixed mode removes the toggle and divider.
After the 200 millisecond transition, Icon uses 48 pixels and Offcanvas releases all navigation width.
Icon centers the seven main icons and retains CircleUser and a transparent 16-pixel company icon.
Hide group titles, suffixes, carets, children, text and company and footer chevrons. Show route labels as tooltips.
Reject residual space in Offcanvas and loss of the selected route on reopening.

## Dashboard heading and Options

[Heading image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured Playground starts near (508,220).
“A quick view of your workspace activity.” starts near (508,258). Options occupies x1039–1107, y209–232.
Source uses a semibold double-extra-large parent heading over small muted text with four pixels between them.
Keep the rounded outlined Options button at the top right. Allow the heading column to shrink with a 16-pixel minimum gap.
Show Icon mode, Offcanvas mode, Fixed mode, a separator, Right Side, Click to Open and Dynamic Children.
Only Icon mode starts checked. Check exactly one mode and each enabled option. Reject permanent inline option buttons.

## Summary

[Cards image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured y291–421, x508–699, 712–903 and 916–1107.
Left edges of text align at x525,729,933. Label, value and detail start near y314,350,390.
Source uses one row of three equal flexible white cards with 12 between them, 16 padding and 8 vertical gaps.
Use large theme corners and one-pixel borders. Use muted small labels, semibold double-extra-large values and muted extra-small details.
Keep all three columns inside the dashboard. Reject stacked cards or swapped details.

| Label | Value | Detail |
| --- | --- | --- |
| Active projects | 12 | +2 this week |
| Team members | 28 | 4 online |
| Tasks completed | 84% | +6% this month |

## Recent activity

[Activity image](../../../../design/explorer-review/reference/light/66-sidebar.jpg) · Measured x508–1107, y446–1336. Keep the empty lower area.
Recent activity starts at x525 opposite Today near x1057. A horizontal separator crosses the panel at y488.
Muted circles center at x541 and y523,591,659. Text starts at x569.
Source adds eight pixels above the normal 16 gap. Match the card border and radius. Fill remaining height and clip at dashboard edges.
Use 16 horizontal and 8 vertical header padding. Use medium title weight and extra-small muted Today.
Use 12 vertical row padding, a 32-pixel circle with a small icon and 12 pixels before the text.
Place the muted extra-small time two pixels below the small title. Reject extra separators or reordered times.

| Icon | Title | Time |
| --- | --- | --- |
| CircleCheck | Design review completed | 12 minutes ago |
| File | Project brief updated | 1 hour ago |
| CircleUser | Maya joined the workspace | 3 hours ago |

## Manual evidence still required

Compare every icon shape, direction, tile, badge, hover, tooltip, check mark, switch track and active fill.
Check font size and weight, colors, corners, border thickness, separators, internal padding, text baselines and truncation.
Measure the page frame, footer pinning, card edges, activity panel, menu placement and scrolling.
Check transition timing, clipping and full width recovery. Capture dark mode and all changed states separately.
The desktop checks cannot establish these paint details from text and named control bounds.
