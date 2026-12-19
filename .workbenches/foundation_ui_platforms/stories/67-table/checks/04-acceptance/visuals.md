# Table visual checks

## Light capture at Medium

Use [the original Kit image](../../../../design/explorer-review/reference/light/74-table.jpg), 1141 × 1399 pixels.
Measurements below use approximate screenshot pixels from the upper left. Each rectangle gives left, top, width and height.
Text positions describe visible ink. Compression can change sampled colors.

The white page starts at x 255. The bold black Table title starts near (271, 61).
The gray description starts near (271, 100). It reads “A basic table component for directly rendering tabular data.”
A thin rule at y 135 separates the heading from the controls.
The right-aligned white “Size: Medium” button occupies (1020, 152, 105, 24). It has a thin gray rounded outline.
Leave 16 pixels at the right. Reject a caret, style toggle, reset button or additional section.

## Default

[Kit Default](../../../../design/explorer-review/reference/light/74-table.jpg) starts with a gray regular heading at (271, 204).
The rounded white section frame occupies (271, 232, 854, 375). Its thin gray edge surrounds 16 pixels of padding.
The inner table starts at (288, 249) and spans 820 pixels. It has no second frame.
The pale header covers y 249–280. The body starts at y 281. Invoice and Status start at x 296 and 396.
Status covers two cells. Method text starts at x 576 without a heading.
Amount and Date end near x 919 and 1100. Align both headings and values to the right.
Use regular dark sans-serif body text, approximately 14 pixels, below the larger 16-pixel section label.
Use muted gray header, footer and caption text. Reject icons, interior vertical lines and stripes.

| Invoice | Status outline and text | Method | Amount | Date | Row center |
| --- | --- | --- | --- | --- | --- |
| INV001 | Paid green | Credit Card | $250.00 | 2024-01-15 | 297 |
| INV002 | Pending amber | PayPal | $150.00 | 2024-02-01 | 329 |
| INV003 | Unpaid red | Bank Transfer | $350.00 | 2024-02-15 | 361 |
| INV004 | Paid green | Credit Card<br>Master Card / Visa | $450.00 | 2024-03-01 | 404 |
| INV005 | Paid green | PayPal | $550.00 | 2024-03-15 | 448 |
| INV006 | Pending amber | Bank Transfer | $200.00 | 2024-04-01 | 480 |
| INV007 | Unpaid red | Credit Card | $300.00 | 2024-04-15 | 512 |

Small rounded outline tags measure about 35, 54 and 49 pixels wide for Paid, Pending and Unpaid. Each measures about 18 pixels high.
Keep white interiors and smaller regular text. Thin gray rules separate white rows.
The pale footer spans y 528–558. Total starts at x 296 across three cells. $2,250.00 ends at x 1100 across two cells.
Center “A list of your recent invoices.” at (698, 575). Reject a separate footer date or missing caption.

## Bordered

[Kit Bordered](../../../../design/explorer-review/reference/light/74-table.jpg) follows the first frame after about 52 pixels of white space.
Its gray regular heading starts at (271, 659). Match the Default heading size and left edge.
The rounded white frame occupies (271, 687, 854, 282). Inset the rounded inner border by 16 pixels.
The inner table occupies (288, 704, 820, 248). Its pale header covers y 705–736. The body starts at y 737.
Invoice and Method start near x 297 and 397. Amount and Date end near x 859 and 1099.
Use the same muted header and dark regular body typography as Default.
Repeat exactly the first six rows above without Status. Their centers fall near y 753, 785, 817, 860, 904 and 936.
Only INV002, INV004 and INV006 use pale gray fills. Keep the other rows white with thin horizontal separators.
Reject status tags, icons, vertical rules, INV007, footer, caption or any additional content.

## Both sections

Normal rows measure about 32 pixels high. INV004 measures about 55 pixels in each table.
Keep its two method lines about 23 pixels apart. Center the other values vertically.
Reject clipping, extra wrapping, shifted right edges, overlap, scrollbars or reordered cells at this viewport.
Sampled header and stripe backgrounds approximate #f9f9f9. The white body approximates #ffffff and a divider approximates #eaeaea.
The image shows no hovered row. Compare the [hover and size transitions](../../features/03-story.md#scenarios) separately.

## Source dimensions and states

[TableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L65-L171)
requests 150 logical pixels for Default Invoice and 100 for Bordered, including the corresponding body cells.
The capture shows about 100 pixels between the first two text starts in both sections.
Record this discrepancy. Text starts alone cannot establish the requested width.
The story uses gap_6, theme radius and a one-pixel theme border on Bordered.
Both tables use table_hover. Bordered uses table_even on alternate rows. Restore the underlying fill on exit.

[Cell padding](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sizing.rs)
uses horizontal and vertical pairs in logical pixels.
The [size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L614)
lists XSmall (4, 2), Small (6, 3), Medium (8, 4) and Large (12, 8).
Only the selected size has a check mark. Tags keep their extra-small size.

## Check row colors and recovery

The outer frames cover y 232–606 and 687–968 inclusive.
The [Default Light theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json#L85-L92)
sets white rows, #fafafa stripes and #f5f5f5 hover fills.
Use those source colors for paint checks. The compressed image samples a stripe at (500, 790) as #f9f9f9.

1. Open Table in Default Light at Medium in each delivery mode. Use the reference viewport.
2. Move to the page title. Capture both tables. Verify stripes only on Bordered INV002, INV004 and INV006.
3. Hover near (500, 404). Check that only Default INV004 changes to opaque #f5f5f5 across its full width.
4. Move directly to (500, 785). Check that Default INV004 returns to white and Bordered INV002 changes to #f5f5f5.
5. Move to the page title. Compare all thirteen row fills with the first capture.
6. Repeat the last two steps at (500, 860) and (500, 936) for Bordered INV004 and INV006.
7. Inspect the margins beside each cell. Reject tinted fills, partial highlights, residual highlights or lost stripes.

## Manual evidence still required

Inspect actual glyph edges, font sizes and weights, explicit line rendering, caption centering and clipping.
Check rounded corners, thin separators, padding, tag interiors, text colors and menu check artwork.
Compare all painted icons and unnamed extra items. Confirm the requested widths and spans in layout configuration.
Check theme colors and dark appearance separately. The local set has no dark Table capture.
