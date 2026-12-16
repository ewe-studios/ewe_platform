# Spinner visual checks

Use [Kit Light](../../../../design/explorer-review/reference/light/70-spinner.jpg) in Local and signed Server modes.
The anchors below use screenshot pixels from the top left of the 1141 × 1399 image.
Bounds use left, top, width and height. Text anchors describe visible ink, not layout boxes.

## Measured image

The sidebar ends at x 255. Spinner sits between Speech and StatusBar in a selected row near (12,826,230,28).
The white detail has 16 pixels on each side. Its bold black Spinner title starts near (271,61).
The gray subtitle starts near (271,99). Keep the original wording.

> Displays an spinner showing the completion progress of a task.

A thin divider crosses the detail at y 135. The right-aligned outlined “Size: Medium” control occupies approximately (1020,152,105,24).
The menu starts closed. The area below the last example stays empty until the footer.

Each linked row follows these measurements. Align both gray text lines at x 271.
Use a medium heading above a smaller regular description. Leave approximately 15 pixels from description ink to frame.
Use a white rounded rectangle with a thin light gray outline and no shadow.
Each frame covers columns 271 through 1124 inclusive. Center the group at x 698.
Leave about 40 pixels from each bottom edge to the next heading ink.
Keep one line of symbols with no labels, badges, individual borders or percentage.

| Order and exact heading | Heading and description top | Exact description | Frame bounds | Symbol centers from left and appearance |
| --- | --- | --- | --- | --- |
| 1 [Default](../../../../design/explorer-review/reference/light/70-spinner.jpg) | 191, 215 | An indeterminate loading indicator. | 271,239,854,50 | (698,264) dark Loader |
| 2 [Color](../../../../design/explorer-review/reference/light/70-spinner.jpg) | 328, 352 | Use a color that suits the surrounding status. | 271,376,854,50 | (686,401) blue Loader and (710,401) green Loader |
| 3 [Custom size](../../../../design/explorer-review/reference/light/70-spinner.jpg) | 465, 489 | A fixed pixel size is also supported. | 271,513,854,98 | (698,562) dark Loader with about 58 pixels of visible ink |
| 4 [Icon](../../../../design/explorer-review/reference/light/70-spinner.jpg) | 651, 674 | Replace the default spinner glyph. | 271,698,854,50 | (686,723) dark LoaderCircle and (710,723) cyan LoaderCircle |
| 5 [Easing](../../../../design/explorer-review/reference/light/70-spinner.jpg) | 787, 811 | Customize the rotation timing curve. | 271,835,854,50 | (674,860), (698,860), (722,860) dark Loaders |

The measured top and bottom border rows are inclusive.
They are 239–288, 376–425, 513–610, 698–747 and 835–884 in section order.
For text and symbol ink, count grayscale values below 190 on a scale from 0 to 255.
Custom size ink spans columns 669–726 and rows 533–590 in this image.
The 58 × 58 ink area changes with rotation. The logical box stays square.

## Source dimensions and states

Read [Kit evidence](../../research/01-source.md). Dimensions here use logical pixels with a 16-pixel root font.
The vertical stack uses a 12-pixel gap. Sections add 24 pixels below each example.
Heading and description use a 4-pixel gap. The description uses 12-pixel muted text.
The row wraps and centers its children. The frame hides horizontal overflow.
Keep 8 pixels between symbol boxes and 17 pixels from each vertical edge to the symbol box.
Medium gives 24 pixels between centers. Custom size uses four times the Medium side.
The menu lists XSmall, Small, Medium and Large with sides 12, 14, 16 and 24 respectively.
Check only the current choice. Update all eight adjustable symbols together. Keep Custom size at 64.
Reject clipping, overlap, extra scrollbars, missing or duplicate symbols, wrong centers, reversed colors and unequal gaps.

Loader has eight radial strokes. LoaderCircle has one open arc of radius 9 on a 24-unit square.
Each Loader stroke runs along a radius from about 6 to 10 units. The eight directions differ by 45 degrees.
The ring follows 288 degrees without reversal. Its 72-degree gap has an endpoint distance of about 10.58 units.
Both use round ends, stroke width 2 and no fill. The light group foreground is #171717.
Use blue-600 (#2563eb), green-600 (#16a34a) and cyan-600 (#0891b2).
Use neutral-500 (#737373) for both text lines. Use neutral-200 (#e5e5e5) for the one-pixel outline.
Leave 12 pixels between the title group and the frame. The frame has 16 pixels of inner padding.
Default, Color, Custom size and Icon use ease-in-out. Easing uses linear, bounce(ease_in_out) and ease_out_quint in order.
Repeat every 800 milliseconds about each center. Reduced motion keeps all nine symbols static.
Reject a moving center, a shared curve across Easing, task controls or a completion value.

## Manual checks in both modes

1. Open Spinner in English with the light theme at 1141 × 1399 and normal scale.
2. Capture the whole page at Medium. Compare each table row with its linked Kit image at original size.
3. Check the selected sidebar row, title and subtitle against the anchors above. Reject extra controls below Easing.
4. Inspect text styles. Expect medium section headings, smaller regular descriptions and the same system typeface throughout.
5. Inspect every frame at high magnification. Expect a one-pixel neutral outline, eight-pixel corner radius and no shadow.
6. Pause the capture. Count eight separate rounded strokes on each of seven Loaders. Reject connecting lines or center dots.
7. Check both Icon rings for a single open gap. Reject filled centers, flat caps, extra paths or a closed circle.
8. Inspect the large symbol. The stroke width scales to about 5.33 pixels. The rounded ends stay inside the box.
9. Open Size. Check the four choices in source order. Only Medium has a visible checkmark.
10. Press Escape. Expect the menu to close without changing any symbol. Select Large and reopen the menu.
11. Check that only Large has a checkmark. Compare the nine boxes and colors again.
12. Narrow the detail until Easing cannot fit three symbols. Expect centered wrapped rows without partial symbols or horizontal scrolling.
13. Restore Medium and enable reduced motion. Record two 800-millisecond cycles after the page settles.
14. Inspect the host frame trace. Expect zero Spinner frame requests and no position changes during both cycles.
15. Enable the screen reader and start one named task in the application fixture. Listen through two cycles.
16. Expect one start announcement and no repeated announcement. The gallery itself has no task buttons.
17. Record each mode, capture and trace. Leave unavailable fixture or trace checks open.

The desktop driver reads named path points. It cannot identify unnamed paint, stroke caps or the final rasterized stroke width.
Use the captured image for these checks. Record typography, menu paint, narrow layout and accessibility evidence separately.
