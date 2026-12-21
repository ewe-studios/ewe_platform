# Pagination visual checks

[Light Kit image](../../../../design/explorer-review/reference/light/51-pagination.jpg) · [Scenarios](../../features/03-story.md#scenarios) · [Source](../../research/01-source.md)

## Measurements from the image

The original image measures 1141 × 1399 pixels. Measure from its upper left corner. Coordinates increase right and down.
Rectangles use left, top, width and height in that order. Text bounds describe visible ink, not control bounds.
The ink measurements use an 82 percent grayscale threshold. Compression can shift an edge by one pixel.
The sidebar ends at x 254. The content starts at x 271 and ends before x 1125.
The title “Pagination” starts near (271,61). Below it, read “Pagination with page navigation, next and previous links.” at (271,100).
A thin rule crosses the detail at y 135. The right aligned “Size: Medium” button occupies (1020,152,105,24).
Each white box has a thin rounded gray outline. The top edge at (300,232) reads 225 on all three color channels.
The interior at (300,270) reads 255. The selected outline at (695,273) reads 225.
Use the same center line at x 698 for all four strips. Leave empty space below the last box.

## Source dimensions and styles

Read the [source map](../../research/01-source.md#layout-and-actions). These are source rules, independent of the measured ink.
At a 16 pixel root size, the story gap and section bottom margin each use 24 pixels.
Headings use medium weight, muted foreground and 1.25 line height. The optional smaller caption follows after 4 pixels.
Allow 12 pixels before each outline. Use a one pixel theme border, large theme radius and 16 pixels of inner padding.
Center the strip with 8 pixels of padding and 4 pixels between controls. Keep 8 pixels between a navigation label and its icon.
The section hides horizontal overflow. The strip stays on one line. Reject clipping, overlap, wrapping and controls outside the frame at reference width.
XSmall uses extra small text and 20 pixel buttons. Small uses small text and 24 pixel buttons.
Medium uses small text and 32 pixel buttons. Large uses base text and 32 pixel buttons.
These values give button heights and minimum number widths. Two digits can need more width. Icon buttons stay square.
Only the current number has an outline. Other buttons have transparent backgrounds at rest.
The following sections inherit all these rules unless a state changes their appearance.

## 1. Default

[Kit image](../../../../design/explorer-review/reference/light/51-pagination.jpg)

- Heading ink (272,203,51,13). No caption. Box (271,232,854,82). Row ink (502,267,392,12), centered at y 273.
- Read ChevronLeft, Previous, 1, Ellipsis, 4, 5, 6, Ellipsis, 10, Next, ChevronRight in one dark row.
- Place the outlined 5 at (695,257,32,32). Keep both arrows enabled. The two menus cover 2–3 and 7–9.
- Reject a solid selection, missing gaps, swapped labels or a strip aligned to the left.

## 2. Visible Pages

[Kit image](../../../../design/explorer-review/reference/light/51-pagination.jpg)

- Heading ink (271,365,96,16). Caption ink (271,388,362,12). Use muted extra small text.
- Read “Control how many page links remain visible in a larger result set.” Box (271,413,854,82).
- Row ink (501,448,394,12), centered at y 454. Read ChevronLeft, Previous, 1, 2, 3, 4, 5, Ellipsis, 50, Next, ChevronRight.
- Outline 1 at (586,438,32,32). Fade only Previous and its icon. Keep the other items dark. The menu covers 6–49.
- Reject ten consecutive numbers, a second caption, a missing 50 or an active Previous at page one.

## 3. Compact Style

[Kit image](../../../../design/explorer-review/reference/light/51-pagination.jpg)

- Heading ink (272,546,105,16). No caption. Box (271,575,854,82). Row ink (677,611,42,10).
- Center dark ChevronLeft and ChevronRight at approximately (680,616) and (716,616). Use two equal transparent square buttons.
- Both work at 3 of 10. Give them Previous and Next names. Reject printed labels, numbers, ellipses and selection borders.
- Reject unequal sizes, vertical displacement and reversed arrows. At page one only the left arrow fades.

## 4. Disabled

[Kit image](../../../../design/explorer-review/reference/light/51-pagination.jpg)

- Heading ink (272,708,61,13). No caption. Box (271,737,854,82). Row ink (502,772,392,11), centered at y 778.
- Read ChevronLeft, Previous, 1, Ellipsis, 3, 4, 5, Ellipsis, 10, Next, ChevronRight. Outline 4 at (695,762,32,32).
- Fade all controls together, including both gaps and the selection border. Keep the section heading at normal contrast.
- Reject any active item, missing last page, extra number, open menu or movement when another example changes.

## Check size changes and selection contrast

Repeat these steps in Local and signed Server modes. Use English, the light theme and a 1141 × 1399 viewport.
Use the [original capture](../../../../design/explorer-review/reference/light/51-pagination.jpg) at one image pixel per screen pixel.

1. Open Pagination at Medium. Move the pointer off the controls. Exclude focus and hover effects.
2. Inspect the horizontal frame edges at x 300. The first and last painted rows are inclusive.
   Expect 232–313, 413–494, 575–656 and 737–818. Each box is 82 pixels high.
3. Sample the outer left edge at mid-height with a pixel picker. Record red, green and blue separately.
4. Compare the samples below. Each reference value applies to all three channels.
5. Reject a missing or solid outline. Reject a disabled outline as dark as either active outline.
6. Choose 6 in Default and 50 in Visible Pages. Press Compact Style’s left arrow twice.
7. Open Size and check the order XSmall, Small, Medium, Large. Only Medium has a check mark.
8. Select Small, Large, XSmall and Medium in sequence. Reopen the menu after each choice and check only that choice.
9. Close the menu after each inspection. Check all four button heights against the table below.
10. Keep pages 6, 50, 1 and 4. The accepted change count stays at four.
11. Check outlines on 6, 50 and muted 4. Check that 5 in Default and 1 in Visible Pages lose their outlines.
12. Keep Next unavailable at 50. Only the right compact arrow works. No disabled control accepts input.
13. At Medium, compare frame edges again. Reject any permanent displacement or residual shrinkage.

| Initial sample | Position | Measured channel value |
| --- | --- | --- |
| Default 5 | (695,273) | 225 |
| Visible Pages 1 | (586,454) | 225 |
| Disabled 4 | (695,778) | 240 |
| Default 4 and Disabled 3 | (659,273) and (659,778) | 255 |
| One pixel inside each central outline | (696,273) and (696,778) | 255 |

| Choice | Source button height | Derived box height with padding and borders |
| --- | --- | --- |
| Small | 24 | 74 |
| Large | 32 | 82 |
| XSmall | 20 | 70 |
| Medium | 32 | 82 |

Only the opening Medium image supplies measured colors and frame positions. The other sizes follow the Kit source.
The Mac border observer samples one pixel inside the left edge. Both inner samples are white.
The simulated desktop compares painted edge widths and relative strength after Next selects page 2.
It checks active 5 and 2 against disabled 4. It rejects outlines on their neighbors and the former selection.
Inspect final composited colors and all four size states manually. The live observer cannot resolve these one pixel edges.

## Evidence still required

The live tests compare named items, accessible icon names, button bounds, row centers, section order and enabled states.
They allow one logical pixel for rounding. The simulated navigation tests read selection flags for pages one through three.
Check the following separately in each delivery mode.

- Compare actual icon paths, direction, stroke, printed labels, font face, size, weight, line height and baseline.
- Compare colors, opacity, corner radii, border thickness, selection paint and exact heading ink.
- Measure the section frames, outer margins, padding, exact vertical distances and clipping. Inspect unnamed or duplicate items.
- Check hover tooltips, keyboard focus paint, menu placement and the disabled menu. Verify hidden page selection.
- Check selection flags after other actions. Count outgoing commands separately from accepted changes.
- Inspect narrow and wide detail and preview surfaces. No dark Kit capture exists here. Keep dark visual comparison open.
- The agreed Explorer summaries and change count have no counterpart in the Kit image. Review their placement separately.
