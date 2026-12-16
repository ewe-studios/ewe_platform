# Toolbar visual checks

Use the [original light Kit image](../../../../design/explorer-review/reference/light/81-toolbar.jpg).
The image measures 1141 × 1399 pixels. Read positions from the top left.
Each rectangle gives left, top, width and height in image pixels. Text positions give approximate ink starts.
At other widths compare margins, centres and gaps. Keep the source widths for both rows at the desktop test width.

## Source dimensions

See the [Kit story and component](../../research/01-source.md).
The story centres two sections in a full-width column with `gap_6`.
Each section sets 640 logical pixels. Each toolbar fills that width.
Both have a one-pixel theme border and the theme corner radius.
Document, History and Formatting use `gap_1`. Three vertical separators use `h_5`.
Font, Search and Order status use `w_40`. Market uses `w_32`. A flexible spacer follows Order status.

| Size | Minimum height | Padding and gap | Type |
| --- | --- | --- | --- |
| Medium | `min_h_12` | `p_2`, `gap_2` | `text_sm` |
| Small | `min_h_8` | `p_1`, `gap_1` | `text_sm` |
| XSmall | `min_h_7` | `p_1`, `gap_1` | `text_xs` |

## Page and size menu

[Kit page](../../../../design/explorer-review/reference/light/81-toolbar.jpg) · Measured light image

The white detail area starts at x 255. The black bold Toolbar title starts near (271,61).
The grey sentence at (271,100) reads “Groups commands and controls into one keyboard-navigable row.”
A thin grey rule crosses the page at y 135.
The white rounded Size: Medium button has a thin grey outline at (1020,152,105,24).
Align its right edge with both frames. Use regular dark text without a leading icon.
Keep one line. Reject a left-aligned button, extra settings, clipped text or an open menu at rest.

The image shows the closed menu only. Source order is XSmall, Small, Medium, separator, Disabled.
Check marks identify exactly one size and independently indicate Disabled. Initially only Medium has a mark.
Keep the menu usable when the examples are disabled. Reject a Large option or a second size mark.

## Default

[Kit Default](../../../../design/explorer-review/reference/light/81-toolbar.jpg) · Measured light image

Default starts near (271,204). The smaller line at (271,227) reads “Keep document, history, and formatting commands in one compact editor toolbar.”
Use regular grey text for both lines. Align them with the frame at (271,251,854,84).
Centre the bar at (378,268,640,50). Leave 107 pixels on each side and 17 above and below.
Both white rectangles have thin light grey rounded borders.
Centre regular dark text and dark line icons on y 293. Controls are 32 pixels high.
Read left to right.

1. Plus at x 403 precedes New. Save at x 476 precedes Save.
2. Undo2 at x 564 and Redo2 at x 600 have no visible captions. Their tooltips read Undo and Redo.
3. B, I and U centre near x 648, 684 and 720. Only B has a pale grey rounded pressed background.
4. The outlined font trigger at (752,277,160,32) shows Inter with a grey ChevronDown near x 893.
   Leave 106 pixels from the trigger end to the bar edge.

Separate these four blocks with thin grey lines at x 539, 623 and 743 from y 283 to 303.
Leave eight pixels beside each line and four between adjacent formatting controls.
Reject visible group names, a Bold status line, swapped icons, missing or extra commands, dividers or check marks.
Reject unequal group spacing, shifted centres, resized fields, clipping, wrapping or overflow.

## Mixed controls

[Kit Mixed controls](../../../../design/explorer-review/reference/light/81-toolbar.jpg) · Measured light image

Mixed controls starts near (271,387). The smaller line at (271,410) reads “Select and Combobox inherit the same density while preserving their own popup behavior.”
Match the regular grey type and left edge above.
The frame at (271,434,854,84) and bar at (378,451,640,50) repeat the white fill and rounded light grey borders.
Both start 183 pixels below their Default counterparts. Keep the same 107 and 17 pixel margins.
Align controls on y 476. Use regular dark type for values and grey for empty fields.
Leave eight pixels between adjacent rounded fields with thin grey borders.

1. Search at (387,460,160,32) starts empty. A dark Search icon near x 405 precedes the Search placeholder.
2. Market at (555,460,128,32) shows All markets. Its grey ChevronDown centres near x 664.
3. Order status at (691,460,160,32) has no selection. Its grey ChevronDown centres near x 832.
4. Leave flexible space before RotateCw and Settings2. Centre the dark icons near x 953 and 993.
   Their tooltips read Refresh and Configure columns. Show no captions or dividers.

Reject swapped widths, a displaced action pair, extra fields, missing icons, overlap, clipping, wrapping or overflow.
Keep the page empty below this frame. Reject a third example.

## Evidence still required

The named desktop checks cannot prove the exact typeface, weight, painted colours, stroke widths, corner radii or icon artwork.
Inspect the rendered pixels for these details, text clipping, unnamed extra content and focus indicators.
Verify the four hover tooltips and the three accessible group names separately.
Check narrow overflow, dark appearance, open menu geometry and disabled styling directly.
The light image gives no measurements for those states. Record external signed Server evidence separately.
