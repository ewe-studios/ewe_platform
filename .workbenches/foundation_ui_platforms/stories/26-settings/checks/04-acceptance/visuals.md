# Settings visual checks

## Measurement key

All three originals measure 1141 × 1399 pixels. Coordinates start at the top left.
Each rectangle gives left, top, width and height in screenshot pixels. Text anchors approximate the first ink.
Use [light][L], [light after scrolling][S] and [dark][D] at original scale.
Compare relative alignment when the host frame differs. Do not count the pointer or window decorations.

[L]: ../../../../design/explorer-review/reference/light/62-settings.jpg
[S]: ../../../../design/explorer-review/reference/light/62-settings-page2.jpg
[D]: ../../../../design/explorer-review/reference/dark/62-settings.jpg

## Header and toolbar

[Light][L] · [Scrolled][S] · [Dark][D]

The gallery rail ends at x254. The panel starts at x255 below y33.
Bold Settings starts near (271,61). The muted subtitle starts near (271,100).
It reads “A collection of settings groups and items for the application.”
Thin rules at y135 and y176 enclose one row of four small rounded outline buttons.
Read left to right. Each button starts at y144 and measures 24 high. Gaps measure 8.

| Text | Left | Width |
| --- | ---: | ---: |
| Open General › Font | 263 | 150 |
| Reveal Line Height | 421 | 138 |
| Reveal Auto Update | 567 | 146 |
| Search "update" | 721 | 125 |

Muted Showing: General starts near (854,150). Substitute the current page name after navigation.
Reject reordered, wrapped, clipped or extra commands.

## Navigation and page header

[Light][L] · [Scrolled][S] · [Dark][D]

The navigation spans x255–504 below y176. A thin divider at x505 separates the page.
The outlined search field (267,189,226,32) has a Search icon then muted Search...
Small muted Preferences starts near (275,244). General occupies (267,265,226,28).
Place Settings2 near x282, General at x297 and ChevronDown near x475.
A vertical guide at x281 precedes Appearance, Font and Other at x300 with centers y309,341,373.
Small muted Application starts near (275,400). Cpu leads Software Update at y435.
Info leads About at y471. Only About has a right disclosure in this collapsed state.
General has a pale gray selection in light and charcoal in dark.
The scrolled view moves that selection to Other (292,359,201,28).
The page header spans x506–1140 down to the rule at y235. General begins near (521,200).
A small Info follows at x592. The dark capture shows Undo2 at x1113 for Reset All.
Reject that reset action on unchanged light General. Keep the header and navigation fixed during page scrolling.

## Shared group appearance

[Light][L] · [Scrolled][S] · [Dark][D]

Medium muted group titles start at x521. Rounded one-pixel outlines run from x521 to x1125.
Leave 16 pixels to the panel edge. Inside, align labels at x538 and field ends at x1108.
Use regular labels above smaller or equally sized muted descriptions. Center controls against the combined text block.
Use black on white with gray descriptions and pale rules in light mode.
Use near-white on near-black with lighter gray descriptions, charcoal fields and subdued rules in dark mode.
Keep groups free of row dividers. Reject extra rows, swapped groups, misaligned edges and cropped values.
Switches measure 36 × 20. An active thumb sits right on a contrasting track. An inactive thumb sits left.

## Appearance

[Light][L] · [Dark][D] · [Clipped continuation][S]

Title near y256. Outline (521,288,604,336). Read down the following rows.

| Label | Description | Field |
| --- | --- | --- |
| Dark Mode | Switch between light and dark themes. | Switch centered at y326, off in light and on in dark |
| Auto Switch Theme | Automatically switch theme based on system settings. | Empty square (1092,389,16,16). Description wraps before settings. |
| resettable | Enable/Disable reset button for settings. | On at y467 |
| Group Variant | Select the variant for setting groups. | Outline (1015,510,93,32) |
| Group Size | Select the size for the setting group. | Medium (1010,569,98,32) |

Both selectors end with ChevronDown. Source options in order are Normal, Outline, Fill and Medium, Small, XSmall.
Reject an extra reset icon on unchanged values or a check mark in the empty box.

## Font

[Light][L] · [Scrolled][S] · [Dark][D]

Title near y660. Outline (521,692,604,241). After scrolling the outline begins at y599.
Font Family sits above “Select the font family for the story.” Arial and ChevronDown occupy (1033,714,75,32).
Source order is Arial, Helvetica, Times New Roman, Courier New.
Font Size precedes “Adjust the font size for better readability between 8 and 72.”
Line Height precedes “Adjust the line height for better readability between 8 and 32.”
Both descriptions wrap. Minus and Plus flank centered 14 and 12 with icon centers 94 pixels apart in separate 128 × 32 outlines at x980, y785 and y867.
Reject reversed icons, unequal field widths and exchanged limits.
The muted footer at (521,947) reads “Font preferences apply to this story only.” Keep it outside the outline.

## Other

[Full light section][S] · [Light start][L] · [Dark start][D]

The title moves from y1000 to y907. The outline moves from y1032 to (521,939,604,415).
Use scrolled coordinates below. Disable Settings precedes “Lock the other settings.”
Foo precedes “Find me by searching for my sibling”. Both switches start off at y977 and y1036.
“View source, report issues, and follow project updates.” shares a row with the outlined Repository... button (981,1074,127,32).
Globe precedes the button text. Density precedes “A custom element field with reset support via `on_reset`.”
Comfortable (922,1139,101,32) uses the contrasting solid fill. Compact (1027,1139,81,32) uses an outline.
CLI Path starts near (538,1208). CLI means command-line interface.
The description reads “Path to the CLI executable.” then “This item uses Vertical layout. The title,description, and field are all aligned vertically with width 100%.”
The full-width input (538,1305,570,32) reads /usr/local/bin/bash.
Reject a side-by-side path layout. The first views clip this field at the bottom bar, y1370.
Scrolling moves the content up 93 pixels and exposes the complete input above that bar.

## Source dimensions and uncaptured states

[Kit story](../../research/01-source.md) · [General layout only][L] · [Dark palette only][D]

Source values use Kit units. The story adds zero outer padding. The toolbar uses gap_2, p_2 and border_b_1.
Navigation defaults to 250 logical pixels with a 160–360 resize range.
Other permits wrapping with gap_3. Density uses gap_1. Apply half opacity to the disabled custom repository row.
Use the same page padding, group style, typography and trailing alignment for the following sections.
Their exact pixel bounds and overflow have no capture.

### Software Update and Updates

[Navigation anchor][L] · [Dark navigation][D]

Cpu leads Software Update. Show one Updates group. Both switches start on.
Enable Notifications precedes “Receive notifications about updates and news.”
Auto Update precedes “Automatically download and install updates.”
Reject a separate Updates navigation child or a change to notifications when Auto Update changes.

### About and Links

[Navigation anchor][L] · [Dark navigation][D]

Expand About to expose Links. Center the untitled full-width stack with gap_3.
Place GalleryVerticalEnd at size_16 above GPUI Component. Follow with small muted text.
It reads “Rust GUI components for building fantastic cross-platform desktop application by using GPUI.”
The names reproduce Kit text. GUI means graphical user interface.
Follow with Links and three trailing outline buttons in order. Keep the crate name in code style.

| Label | Description | Button |
| --- | --- | --- |
| GitHub Repository | Open the GitHub repository in your default browser. | Repository... |
| Documentation | Rust doc for the `gpui-component` crate. | Rust Docs... |
| Website | Official website and documentation for the GPUI Component. | Website... |

Reject a missing introduction, a fourth link, a Globe on these buttons or a destination assigned to another row.

## Measured surface samples

Read the original [light][L], [scrolled light][S] and [dark][D] images at 1141 × 1399.
Each gray value gives the same intensity for red, green and blue on a scale of 0 to 255.
These are decoded image samples. Compression and color conversion can shift them from the source values.

| Surface | Pixel (x,y) in first views | Light | Dark |
| --- | --- | ---: | ---: |
| Search left edge | 267,205 | 224 | 41 |
| Search interior | 410,201 | 255 | 21 |
| Navigation background | 400,600 | 249 | 13 |
| Group Variant left edge | 1015,526 | 225 | 42 |
| Group Size left edge | 1010,585 | 225 | 43 |
| Font Family left edge | 1033,730 | 224 | 42 |
| Font Size left edge | 980,801 | 226 | 42 |
| Line Height left edge | 980,883 | 226 | 42 |
| Repository... left edge | 981,1183 | 225 | 43 |
| Appearance, Font and Other left edges | 521,526 and 521,730 and 521,1129 | 224 | 34 |
| Appearance, Font and Other interiors | 951,526 and 969,730 and 1008,1129 | 255 | 13 |

In [scrolled light][S], the path edge at (538,1321) measures 225.
Subtract 93 from each group and field y position above, except Search. Navigation stays fixed.
The dark image ends before the path field. Use the source input border for that live check.

## Source values and desktop checks

The [Kit theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json) sets light input edges to neutral-200 and dark edges to #2f2f2f.
The [palette](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json) gives neutral-200 as #e5e5e5 and neutral-950 as #0a0a0a.
The [group renderer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/group_box.rs#L142-L176) leaves Outline transparent over the page background.
Fill uses #f5f5f5 in light and neutral-950 in dark. Normal removes the border and inner padding.

The six desktop cases sample the left edges of Search, Group Variant, Group Size, Font Family, Repository... and CLI Path.
Allow six levels per channel around 229 in light and 47 in dark. This covers the measured edge shifts.
Sample each group separately, 64 logical pixels before Group Variant, Font Family or Foo at the control midpoint.
Round to the nearest whole window percentage. Reject samples outside the row or outside the clear space.
Allow three levels around 255 in light and 10 in dark. Reject a dark input fill of 21 on a group.
