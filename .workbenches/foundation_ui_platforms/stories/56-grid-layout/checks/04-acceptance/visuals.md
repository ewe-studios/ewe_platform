# GridLayout visual comparison

[Local light capture](../../../../design/explorer-review/reference/light/31-gridlayout.jpg) · [Source](../../research/01-source.md)

## Measured image pixels

The image measures 1141 × 1399 pixels. Coordinates start at the top left.
Each rectangle gives approximate left, top, width and height in image pixels.
Allow one pixel for rounded edges. The source dimensions appear separately below.

The navigation ends at x 254. The page starts at x 271 and ends near x 1125.
The bold black GridLayout heading starts near (271, 61). Its gray description starts near (271, 100).
It reads “A grid whose items can be dragged and resized into place.”
A pale line separates this white header from the two examples at y 135.

### Dashboard

[Dashboard in the light image](../../../../design/explorer-review/reference/light/31-gridlayout.jpg)

The gray Dashboard heading starts near (271, 155). Its smaller description starts near (271, 179).

> Drag a tile to move it and drag its corner to resize it. Click a tile, then use the arrow keys to move it and Shift with the arrow keys to resize it.

The rounded white frame measures (271, 203, 854, 453). Its thin outline is light gray.
The control row starts at (288, 220). The centers align at y 232.
Vertical, Horizontal and Free share an outlined group about 197 × 24. Vertical has a gray fill.
Prevent collision and One column show gray tracks with white knobs on the left.
Editable has a black track and a white knob on the right.
The three switches start near x 501, 667 and 805. Each track measures about 36 × 20.
Reset layout occupies an outlined button near (918, 220, 98, 24).
Leave 16 pixels between groups. Keep all labels black.
The Dashboard frame includes rows 203 through 655. The Drag Handle frame includes rows 755 through 1036.

| Control | Rectangle including its label | Gap before control |
| --- | --- | --- |
| Vertical | 288, 220, 67, 24 | 0 from grid left |
| Horizontal | 355, 220, 84, 24 | 0 |
| Free | 439, 220, 46, 24 | 0 |
| Prevent collision | 501, 222, 150, 20 | 16 |
| One column | 667, 222, 122, 20 | 16 |
| Editable | 805, 222, 97, 20 | 16 |
| Reset layout | 918, 220, 98, 24 | 16 |

The separators occupy x 354 and 438. The preceding button includes each separator in this table.
Switch widths include the text area. We infer the right edge from the next control and the group gap.
The three label areas begin near x 545, 711 and 849. The knobs start at x 503, 669 and 823.
All three knobs start at y 224.

The grid measures (288, 256, 820, 352). It has 12 equal columns and 12-pixel gaps.
Each white card has a thin gray rounded border. The title starts about 17 pixels inside the left edge.
Use small gray titles and details. Align the large black values with the titles.
The bottom right has a gray corner mark except on Notes.

| Tile | Rectangle | Value | Detail from source |
| --- | --- | --- | --- |
| Revenue | 288, 256, 404, 196 | $48,210 | Up 12% from last week |
| Orders | 704, 256, 196, 92 | 1,284 | 312 awaiting shipment |
| Visitors | 912, 256, 196, 92 | 23,906 | Peak at 14:00 |
| Conversion | 704, 360, 404, 92 | 5.4% | Target 6% |
| Refunds | 288, 464, 265, 144 | 18 | Two need review |
| Inventory | 565, 464, 266, 144 | 92% | Three products low |
| Notes | 843, 464, 265, 144 | Pinned | Locked in place: other tiles flow around it |

The short cards clip the details of Orders, Visitors and Conversion.
Notes wraps its detail after “flow”. Revenue leaves more space between its title and value.
The small gray monospaced report starts near (288, 624). It reads “Rearrange a tile to see the saved layout.”

### Drag Handle

[Drag Handle in the light image](../../../../design/explorer-review/reference/light/31-gridlayout.jpg)

The gray Drag Handle heading starts near (271, 708). Its smaller description starts near (271, 731).

> Tiles move only by their header, leaving the body free for its own pointer interaction.

The rounded white frame measures (271, 755, 854, 282). Its outline is light gray.
The six-column grid measures (288, 772, 820, 248). It uses 12-pixel gaps.
The first row splits equally. The second splits one third to two thirds.
Each card has a light gray header about 40 pixels high with a thin lower border.
Align its small gray title and large black value about 17 pixels from the left.
The white body has small gray detail text below the value. Each of the four cards has one resize mark at its bottom right.
There is no drag icon, control row or report.

| Header | Rectangle | Value | Detail from source |
| --- | --- | --- | --- |
| Revenue | 288, 772, 404, 144 | $48,210 | Up 12% from last week |
| Orders | 704, 772, 404, 144 | 1,284 | 312 awaiting shipment |
| Visitors | 288, 928, 265, 92 | 23,906 | Peak at 14:00 |
| Conversion | 565, 928, 543, 92 | 5.4% | Target 6% |

The second row clips both details. Keep the blank area below the frame.

## Source dimensions and states

The story uses a vertical stack with gap_6. Each section also has a bottom margin of mb_6.
Section titles use medium weight. Descriptions use text_xs and the muted foreground.
The [switch source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/switch.rs#L206-L329) sets a 36 × 20 track and a 16 × 16 knob.
The knob has a two-pixel inset. Its left offset changes from 2 to 18 when checked.
The gap_2 spacing leaves eight pixels between track and label in the capture.
The control row wraps with gap_4. The dashboard stack uses gap_3.
Each grid row measures 2.5 root font units. The theme supplies the medium gap.
Cards clip overflow and use the large theme radius and a one-pixel border.
Dashboard cards use p_4, gap_3 and space between title and body.
Lower headers use px_4 and py_2 with a one-pixel bottom border. Lower bodies use p_4.
Titles use medium text_sm. Values use semibold text_2xl. Details use text_sm with gap_1 above them.
The report uses monospaced text_xs.
The resize target measures 16 × 16 logical pixels. The mark measures 6 × 6 with a three-pixel inset.
Only its right and bottom edges have two-pixel strokes. Hover changes muted opacity from 35% to 90%.
Dragging raises the card and shows a dashed placeholder. Keyboard focus replaces the primary selection ring.
One column and disabled editing remove dashboard grips. The lower grid stays editable.

## Rejection and remaining visual checks

Reject swapped sections, shifted edges, unequal gaps, wrong spans, wrong control order and a grip on Notes.
Reject missing or extra sections, controls, cards, icons, header strips and reports.
Reject text that escapes a card, covers a grip or changes a value.

The desktop checks compare named text, relative bounds, states, input results and painted corner marks.
They also measure the switch tracks and knobs, including knob travel and control spacing.
The test window is taller than the capture. Use the image dimensions for the manual comparison.

### Manual comparison in each delivery mode

1. Open GridLayout in English with the default light theme at 1141 × 1399. Start at the top.
2. Compare both frames with the local image at full scale. Check the outer edges, rounded outlines and white fills.
3. Count two sections, seven controls, seven upper cards, four lower cards and one report. Reject extra icons.
4. Compare the weight and color of each heading, value and detail with the image. Check the five clipped details.
5. Toggle each switch twice. Expect a black track when on, a gray track when off and a white knob throughout.
6. Check the label gap against the table. Reject overlap, a second knob or a label that shifts during the toggle.
7. Select Free. Drag the center of Notes down 156 pixels and release. Compare all seven areas with the table.
8. Check that Notes still shows “Pinned” in black. Its gray detail wraps after “flow” without covering the border.
9. Check the bottom right of Notes. Expect no resize mark or diagonal resize cursor. Expect “Selected: notes” below Dashboard.
10. Hover over the Orders corner in each section. Expect a darker corner and a diagonal resize cursor.
11. Drag upper Orders down seven rows. Hold before release. Expect a raised card and a dashed placeholder.
12. Release and press Left Arrow. Expect one keyboard focus ring in place of the selection ring.
13. Drag the lower Orders body down five rows. Expect no movement. Repeat from its shaded header and expect movement.
14. Verify both Orders cards have resize corners. Only the lower one requires its header for movement.

The driver cannot enumerate all unnamed children or count change events.
Only a light image exists. Dark appearance and intermediate interaction states lack matching images.
