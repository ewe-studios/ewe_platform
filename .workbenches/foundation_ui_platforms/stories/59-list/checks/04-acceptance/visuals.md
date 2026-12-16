# List visual checks

[Default Light capture][kit] at 1141 × 1399 pixels. Compare the same fixed values in Local and in-process Server.
Coordinates below use the upper left of the image as zero. Text positions are approximate ink centers vertically.
The capture shows the window chrome above y34 and a status bar below y1370.
The left navigation ends at x254. Keep its selected List row separate from the detail search.

## Measured pixels

- [Page][kit] starts at x271. Bold black List centers near y70. Gray “A list displays a series of items.” centers near y107.
  The divider spans the detail at y135. Keep 16 pixels of horizontal inset on each side.
- [Toolbar][kit] spans x1001–1125 and y152–176. Join Go To and Options at x1056.
  Use compact black labels on white, a thin gray outline and rounded outer ends. Neither menu starts open.
- [Results][kit] fill x271–1125 and y192–1354. Leave 16 pixels below the toolbar.
  Use a white surface with one thin light gray rounded border. Keep the scroll area inside this frame.
- [Search][kit] fills the first 33 pixels inside the frame. Center a gray magnifier near (287,209).
  Start gray Search... at x300. Place the divider at y225. Hide Clear until input has text.

## Industry anchors in measured pixels

Each linked group uses the same layout. Read the header, then each company, then the muted footer.
Place a gray folder near x295 and the industry at x310. Follow it with “(section: N)” on the same line.
Start black names near x289 and black prices near x969. End the smaller colored changes near x1102.
Align each quote vertically with its name. Keep 36 pixels between consecutive company centers.
Start each footer at x288. Print “Total N items in section.” even for one item.
Leave about 41 pixels between the footer center and the next heading center. Keep the white rows unselected.
Use green for gains and red for losses. Preserve the minus sign and omit a plus sign.

| Industry and index | Heading y | Row y and exact content in order | Footer y and count |
| --- | ---: | --- | --- |
| [Staffing and Recruiting (section: 1)][kit] | 246 | 279 Feeney and Hartmann Group · 951.77 · -11.12%<br>315 Veum Group · 66.80 · 31.78% | 347 · 2 |
| [Commercial Real Estate (section: 4)][kit] | 388 | 421 Brekke and Witting Group · 743.29 · -16.81% | 453 · 1 |
| [Program Development (section: 5)][kit] | 494 | 527 Rippin and Yost and Sons · 240.26 · 30.28% | 559 · 1 |
| [Fine Art (section: 6)][kit] | 600 | 633 Littel and Harris Group · 451.83 · -49.87% | 665 · 1 |
| [Printing (section: 7)][kit] | 706 | 739 Ortiz Inc · 325.11 · -66.98%<br>775 Hand and Rippin LLC · 724.78 · -94.14%<br>811 Stiedemann LLC · 548.54 · -71.94% | 843 · 3 |
| [Education Management (section: 8)][kit] | 884 | 917 Marks and Morar Inc · 696.07 · 11.70%<br>953 Considine and Gleason and Sons · 361.33 · -13.51% | 985 · 2 |
| [Higher Education (section: 9)][kit] | 1026 | 1059 Ryan and Mante and Sons · 309.06 · -20.46% | 1091 · 1 |
| [Writing and Editing (section: 10)][kit] | 1132 | 1165 McDermott and Hessel Inc · 452.60 · 15.42%<br>1201 Veum Group · 40.19 · 29.78%<br>1237 D'Amore and Gerlach and Sons · 855.77 · 17.33% | 1269 · 3 |
| [Chemicals (section: 11)][kit] | 1310 | 1343 Lockman LLC · 799.58 · 20.85% | Outside capture |

The Chemicals footer belongs to the controlled fixture only. Clip further content at the frame edge. Scroll to inspect it.

## Source dimensions and states

[Kit row and header source](../../research/01-source.md) uses a one-pixel border and eight pixels of list padding.
The name stays on one line and clips horizontally at 500 pixels maximum.
Use two 65-pixel slots with an eight-pixel gap at the captured scale.
Align price left and change right. Use 12-pixel change text. Zero uses normal foreground.
Use small muted headings and extra-small muted totals. Apply the theme radius and accent foreground on selection.
During drag, show the company name on an accent surface. Draw one blue two-pixel line at the target gap.
Keep Search during loading. Replace companies with three disabled skeleton rows. Center Inbox alone for no matches.

## Rejection checks and limits

Reject extra or missing groups, icons, rows, menus or totals. Reject duplicate selection, swapped quotes and hidden section numbers 0, 2 or 3.
Reject displaced headers, overlapping text, unequal quote slots, changed margins, wrapping and content outside the clip.
Check exact icon paths, search placeholder, font weight, ink positions, frame paint, corner radii and clipping visually.
Check the drag preview, selection paint, menu check glyphs and dark theme separately. The light image does not show these states.
The desktop bounds checks cannot certify those details. No dark reference image exists here.

[kit]: ../../../../design/explorer-review/reference/light/41-list.jpg
