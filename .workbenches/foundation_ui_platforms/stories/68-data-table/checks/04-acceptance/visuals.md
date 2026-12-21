# DataTable visual checks

Use the Kit captures below. Both measure 1141 × 1399 pixels.
Coordinates start at the top left. Bounds use left, top, right and bottom edges.
A measured edge can vary by one pixel from compression or antialiasing.
The color samples use hexadecimal red, green and blue values. They describe the images only.
Check the same scale before comparing. Keep the native title bar and pointer outside the comparison.
The light image shows the top. The dark image shows a vertical scroll. Do not match their records across themes.

## 1. Page heading

[Light](../../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark](../../../../design/explorer-review/reference/dark/20-datatable.jpg)

- The sidebar ends at x254. Its selected DataTable item spans x12–242 and y838–866.
  It sits between ContextMenu and DatePicker. Keep the highlight neutral gray and the label left aligned.
- The page spans x255–1141. Its heading spans y34–136. A thin neutral rule runs across the bottom.
  The background near (265,180) measures #ffffff or #0d0d0d.
- Start both lines at x271. The semibold title “DataTable” starts near y61.
  The smaller muted description starts near y100. Keep it on one line.
  “A complex data table with selection, sorting, column moving, and loading more.”
- Reject an icon before the title, a second description, clipping, a back button inside the heading or a centered heading.

## 2. Toolbar

[Light](../../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark](../../../../design/explorer-review/reference/dark/20-datatable.jpg)

- Measure one joined strip at (388,152,1125,176). Leave 16 pixels above and below it.
  Align its right edge with the grid. It occupies about 86 percent of the grid width.
- Read the small centered labels from left to right. The measured divider positions are approximate.

| Left | Right | Text |
| ---: | ---: | --- |
| 388 | 493 | Size: Medium |
| 493 | 690 | Header Row Height: Default |
| 690 | 784 | Rows: 5000 |
| 784 | 911 | Extra Columns: 0 |
| 911 | 979 | Options |
| 979 | 1034 | Go To |
| 1034 | 1125 | Export CSV |

Use dark text on near white or white text on charcoal. The outer corners are rounded.
Each internal boundary has one thin rule. The closed controls have no icons.
Reject a second line, detached buttons, double borders, arrows, missing segments or separate resize, move and paging buttons.
The first six segments open menus. The last opens the path prompt.
Check menu order and marks by interaction. Neither image shows an open menu.

## 3. Group rows and heading row

[Light](../../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark](../../../../design/explorer-review/reference/dark/20-datatable.jpg)

- The grid spans (271,192,1125,1318). It has a thin rounded border.
  Sample the heading at (335,210) for #f9f9f9 or #131313. The divider at (671,220) measures #e1e1e1 or #222222.
- At x335 both captures show horizontal rules at y192, 224, 256 and 288. Each band measures 32 pixels.
  Use small muted labels.
  Center Stock above Identity across x271–671. Center Change across x671–871 in the second band.
  Center Quote above Last across x1025–1125. Clip the scrolling groups between the fixed blocks.
  Use the [complete span list](../../features/03-story.md#scenarios) to check the offscreen groups.
- Read ID, Market, Name and Symbol at x271, 331, 391 and 571. Align left with about eight pixels of inset.
  Chg, Chg% and Volume start at x671, 771 and 871. Turnover starts at x971 and clips at Price.
  Price starts at x1025. Align numeric headings to the right with room for the sort mark.
- Expect small paired chevrons near x656, 756, 856 and 1108 at y272.
  Only Symbol, Chg, Chg% and Price show these marks. Reject an arrow on ID or Volume.
  A first sort shows SortDescending. A second shows SortAscending. Check the changed mark on its own heading.
- Reject a merged text summary, a third group level, absent dividers, overlapping labels or Price inside Rankings.

## 4. Stock rows

[Light](../../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark](../../../../design/explorer-review/reference/dark/20-datatable.jpg)

- The first body pixel follows the y288 rule. The bottom border sits at y1317. Rows repeat every 32 pixels with thin neutral rules.
  Align the first light row around y305. Keep the column edges from the heading row.
  Use small single-line text. Align identifiers, markets, names and symbols left. Align numbers right.
  Use muted identifiers, blue US, magenta HK, medium symbols and semibold prices.
- Light shows identifiers 0 through 31. Row 0 reads 0, US, Oshkosh Corp., OSK.US, -1.51, -0.40%, 48.50M and 378.71.
  Row 1 shows +2.76, +7.46%, 47.05M and 37.01. Row 31 ends with 843.61.
- Dark clips rows 226 and 258 at opposite edges. Its first full row reads 227, US, New Oriental Education..., EDU.US,
  -46.79, -5.70%, 38.28M and 820.15. Row 228 shows +67.26, +7.65%, 46.84M and 878.72.
  Compare the actual ellipsis shape against the image. These quotes describe captured samples. Kit generates new records on each run.
- Use green for gains and red for losses. Keep the subtle percentage fill inside its cell.
  Reject wrapped names, a second row index, alternating stripes before activation, blank pinned cells or text across Price.
  Scroll horizontally. The middle values move together. The first four columns and Price stay aligned with their records.
  Reject an extra file list, a second table, a selected row on entry or a loading cover over ready rows.

## 5. Footer

[Light](../../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark](../../../../design/explorer-review/reference/dark/20-datatable.jpg)

- Measure (271,1318,1125,1354). Leave 16 pixels before the application status bar at y1370.
  Sample (735,1330) for #fcfcfc or #141414. Keep the footer flush with the lower grid border.
- Place “Total · 5000 rows · 45 columns” at x283. Align the right report to x1113.
  Both use smaller muted text centered near y1336. Light reads “Current · rows 0..0 · columns 0..0”.
  Dark reads “Current · rows 226..259 · columns 0..5”. These are captured ranges. Use the actual viewport after input.
- Reject a stacked footer, a comma in 5000, a second border, a clipped range or a permanent spinner.
  Neither capture has a cell suffix or completion mark. After a jump append “· cell 5:3” or “· cell 10:7”.
  Clear Selection removes the suffix. Only a pending incremental load shows the small spinner.
  Only the end of the data shows “· complete”.

## Source dimensions and states

The following rules come from Kit source. They describe logical units and styles independently of the pixel measurements.

- [Gallery](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L315-L341) uses p_4, gap_1, text_2xl and a semibold title.
- [Toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L539-L578) uses small outline buttons, square inner corners and right alignment.
- [Columns](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L330-L418) specify 60, 60, 180 and 100 on the left.
  ID permits 40 through 100. Market permits at least 50. Name permits at most 300.
- [Layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1458-L1713) uses text_sm and gap_4.
  The table takes the remaining height. The footer uses min_h_9, px_3, gap_3, text_xs and muted fill at 35 percent opacity.
  The current report uses gap_2.

- [Full loading](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/table/loading.rs) replaces the grid with one header and four adjacent placeholder rows.
  Each row has four bars at half row height. Their widths use w_24, w_48, w_16 and w_24.
  The first three sit together. The last aligns right. Reject a single loading label.
- [Row selection](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/table/state.rs) shows a blank w_3 strip only when Cell Selectable and Row Header are both on.

## Verify the last incremental load

[Light footer](../../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark footer](../../../../design/explorer-review/reference/dark/20-datatable.jpg)

Both images show the initial total. Neither shows a pending load or completion.
The [Kit loader](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L856-L890) starts within 150 rows of the end.
It adds 200 stocks after one second. It stops once the total reaches at least 6000.
The [footer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1691-L1710) puts completion after the visible ranges and any cell suffix.

1. Open a fresh DataTable in each theme and delivery mode. Keep 5000 rows and 45 columns.
2. Enable Options → Lazy Load. Leave Loading off. Keep the selection empty.
3. Choose Go To → Bottom. Watch the right footer for one second.
4. Check for one small spinner before Current. The existing rows stay readable. The full loading placeholders stay hidden.
5. Wait for the spinner to disappear. Check 5200 rows and 45 columns.
6. Repeat the jump after each batch. Check 5400, 5600, 5800 and 6000 rows in order.
7. Reject “· complete” before 6000. At 6000 check “Total · 6000 rows · 45 columns” on the left.
8. Check one “· complete” at the right end of Current. Keep the text on one line.
9. Choose Bottom again. Scroll down over the table and wait another second.
10. Verify identifier 5999 stays last. Reject another spinner, 6200 rows, a missing marker or a duplicate marker.

The desktop test advances the simulated clock. Inspect the transient spinner, its placement and the one-second delay manually.
Record the theme, delivery mode, successive totals and final footer text.

## Separate verification

The desktop examples compare named bounds, values, checked flags, sort image sources, row paint and input results.
Compare both captures manually for the sidebar, font face, weight, baseline, exact colors, border thickness, rounding and ellipsis.
Check the painted icon paths, clipping under pinned cells, stray unnamed elements and actual viewport ranges separately.
Check the spinner, completion, native prompt and cancellation interactively. The images do not show those states.
The current desktop cannot supply the fixed quote fixtures, separate group bounds, placeholder bar bounds, sort image nodes or native path prompt events.
Keep these checks open. A missing observation cannot establish a match.

### Open visual and interaction checks

1. Open each theme at the reference dimensions. Compare the five sections above from top to bottom.
2. Scroll the dark table until row 226 clips at the top. Check row 258 clips above the footer.
3. Scroll right. Verify Turnover moves behind Price. Reject text or rules painted across the fixed cells.
4. Disable Group Headers. Verify both group rows disappear. Re-enable them and compare all spans with the gallery list.
5. Enable Loading. Compare the five placeholder rows and four bars per row with the source dimensions above.
6. Disable Loading. Verify the original rows return. Check that no placeholder covers a quote.
7. Inspect the four unsorted marks at the positions above. Check the paired chevrons on Price.
8. Check the two Price examples separately.
   - Start with paired chevrons and prices 20.00, 3.00 and 100.00. Activate Price once.
     Check the descending mark and the unchanged record order before continuing.
   - Start with the descending mark and the same prices in identifier order. Activate Price once.
     Check the ascending mark and the unchanged record order.
9. With fixed symbols ABC, XYZ and DEF, activate Symbol once. Check XYZ, DEF and ABC with their original prices.
10. Select Cell 5:3. Choose Export CSV. Check the proposed name export.csv in the native save dialog.
11. Cancel. Check the destination stays empty and the footer still ends with “· cell 5:3”.
12. Repeat with an unused destination. Save and compare all 45 headings and the record order.
13. Check a fixed Price of 20.50 exports as 20.500. Reject a success banner on the page.

Run the fixed examples separately. Record them as unavailable until the fixture can supply each required input.
Keep native dialog checks open when the host only supplies an in-memory destination.
