# Pagination visual checks

[Light Kit image](../../../../design/explorer-review/reference/light/51-pagination.jpg) · [Scenarios](gallery.feature) · [Source](../../research/01-source.md)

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
Medium uses small button text and 32 pixel minimum squares. Small uses 24 pixels. Large uses 32 pixels and base text.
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
