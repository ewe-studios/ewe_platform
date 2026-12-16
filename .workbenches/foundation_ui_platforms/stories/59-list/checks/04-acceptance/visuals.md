# List visual checks

[Default Light capture][kit] at 1141 × 1399 pixels. Compare the same fixed values in Local and in-process Server.
Coordinates start at zero in the upper left. Each interval includes both ends. Text positions are approximate ink centers vertically.
The capture shows the window chrome above y34 and a status bar below y1370.
The left navigation ends at x254. Keep its selected List row separate from the detail search.

## Measured pixels

- [Page][kit] starts at x271. Bold black List centers near y70. Gray “A list displays a series of items.” centers near y107.
  The divider spans the detail at y135. Keep 16 pixels of horizontal inset on each side.
- [Toolbar][kit] spans x1001–1124 and y152–175. Join Go To and Options at x1056.
  Use compact black labels on white, a thin gray outline and rounded outer ends. Neither menu starts open.
- [Results][kit] fill x271–1124 and y192–1353. Leave 16 pixels below the toolbar.
  Use a white surface with one thin light gray rounded border. Keep the scroll area inside this frame.
- [Search][kit] occupies y193–224 above the divider. Center a gray magnifier near (287,209).
  Start gray Search... at x300. Place the divider at y225. Hide Clear until input has text.

## Industry anchors in measured pixels

Each linked group uses the same layout. Read the header, then each company, then the muted footer.
Place a gray folder near x295 and the industry at x310. Follow it with “(section: N)” on the same line.
Start black names near x289 and black prices near x969. End the smaller colored changes at x1101.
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

## Measure the artwork and the two quote edges

The following ranges use the [original light image][kit]. Count grayscale values below 191 as ink.
The magnifier occupies x281–292 and y203–214. The nine folders start at x289 and end at x300 or x301.
Each folder spans 11 rows. Their top rows are 239, 381, 487, 593, 699, 877, 1019, 1125 and 1303.
The last folder belongs to Chemicals. The image shows eight complete footers. It cuts off the ninth footer.

Every price starts at x969 or x970. Every percentage ends at x1101.
The upper Veum Group price spans x970–1010 and y309–320. Its green 31.78% spans x1062–1101 and y310–318.
The lower Veum Group price spans x970–1008 and y1195–1206. Its green 29.78% spans x1061–1101 and y1196–1204.
Different digit widths change the opposite edge. Keep both percentages aligned with the other thirteen changes.

## Source dimensions and states

[Kit row and header source](../../research/01-source.md) uses a one-pixel border and eight pixels of list padding.
The name stays on one line and clips horizontally at 500 pixels maximum.
Use two 65-pixel slots with an eight-pixel gap at the captured scale.
The price slot covers x969–1033. The gap covers x1034–1041. The change slot covers x1042–1106.
Align price left and change right. Allow four pixels inside each side of the change label.
The slot positions derive from the row layout in `crates/story/src/stories/list_story.rs` (lines 205–228) and the measured price start. Use 12-pixel change text. Zero uses normal foreground.
Use small muted headings and extra-small muted totals. Apply the theme radius and accent foreground on selection.
During drag, show the company name on an accent surface. Draw one blue two-pixel line at the target gap.
Keep Search during loading. Replace companies with three disabled skeleton rows. Center Inbox alone for no matches.

Kit uses `crates/assets/assets/icons/search.svg` and `crates/assets/assets/icons/folder.svg`.
Compare both icons with the [local Kit capture][kit].

## Manual comparison for each delivery mode

1. On the Mac, open Components, then List, in Local. Repeat every step in the in-process Server.
2. Use Default Light at 1141 × 1399 pixels. Use the [extended reference records](check.md) for the quote comparison.
3. Capture the opening frame at the original scale. Use the detail filter below Go To. Ignore the navigation search.
4. Compare the [search artwork][kit] at the measured bounds. Require one empty circular lens and one attached handle down and right.
5. Reject a solid dot, an open ring, a detached handle or a second magnifier. Check the gray Search... text at x300.
6. Inspect the full divider at y225. Reject breaks, double lines or a line through the icon.
7. Inspect each [folder outline][kit] in heading order. Require a raised left tab, rounded corners and a closed bottom.
8. Reject blank boxes, sharp disconnected strokes, filled interiors, clipped tabs or symbols on prices and totals.
9. At each company center in the table, inspect the first price pixel and the last percentage pixel.
10. Check every sign, digit and percent symbol against the table. Reject clipped or wrapped values even when the slots align.
11. Search for Veum. Check 66.80 in section 1 and 40.19 in section 10. Check both right edges again.
12. Clear Search. Inspect the rounded frame corners. Scroll down to check the Chemicals footer against the fixture.
13. Save each mode's capture separately. Record the first differing coordinate, company or heading and the observed result.

The desktop tests read the search input type, icon class and placeholder. The host exposes no magnifier path.
The folder tests inspect painted path endpoints. They cannot establish continuous curves, stroke color or visible contrast.
The quote tests measure slots. Only the image comparison verifies ink alignment inside them.
The extended fixture uses a taller window for all nine totals. The frame check uses the original window dimensions.

## Rejection checks and limits

Reject extra or missing groups, icons, rows, menus or totals. Reject duplicate selection, swapped quotes and hidden section numbers 0, 2 or 3.
Reject displaced headers, overlapping text, unequal quote slots, changed margins, wrapping and content outside the clip.
Check exact icon paths, search placeholder, font weight, ink positions, frame paint, corner radii and clipping visually.
Check the drag preview, selection paint, menu check glyphs and dark theme separately. The light image does not show these states.
The desktop bounds checks cannot certify those details. No dark reference image exists here.

[kit]: ../../../../design/explorer-review/reference/light/41-list.jpg
