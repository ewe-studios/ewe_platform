# Alert visual checks

## Measured Kit images

Each image measures 1141 × 1399 pixels. Coordinates start at the top left. Ranges include both edge pixels.
These measurements describe the English Medium captures. Compression affects glyph edges.
Compare the same viewport and scroll position before comparing coordinates.

- [Light top](../../../../design/explorer-review/reference/light/03-alert.jpg) and [dark top](../../../../design/explorer-review/reference/dark/03-alert.jpg) show the same layout.
- [Light continuation](../../../../design/explorer-review/reference/light/03-alert-page2.jpg) moves the content up 176 pixels. The page header stays fixed.

The title “Alert” starts near x 271 at y 61–78.
Below it, “Communicate important status changes without interrupting the user's workflow.” occupies y 99–114.
The right toolbar shows “Size: Medium” with text near x 1029–1114.
Each section aligns its heading and description with the left frame edge.
Frames span x 271–1124. Each alert spans x 425–970, with 154 pixels on each side.
The first and last alert borders sit 17 pixels inside each frame vertically.
On the continuation, the Default frame ends at y 220. Variants spans y 312–731.
Banner spans y 823–1113. Its five strips span y 840–884, 893–937, 946–990, 999–1043 and 1052–1096.
Custom icon spans y 1205–1329.
Symbols start near x 442. Text starts near x 469. Close crosses occupy x 941–946.
List marks start near x 477. List text starts near x 489.

## Kit layout rules

[Story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs) · [Sections and toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) · [Alert rendering](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/alert.rs)

Center each two-thirds column inside the padded outline. Each alert fills that column.
Use medium weight headings and extra-small muted descriptions. Keep the section gap at `gap_4` and bottom margin at `mb_6`.
Use a large corner radius on the frame. Hide horizontal overflow.
Use small text, semibold single-line titles and a one-pixel border. Truncate long titles and wrap body text inside the text column.
Round cards and offset their leading icons five logical pixels from the top of the inner row.
Use neutral foreground, background and border for Default, reporting and Custom icon.
Use cyan for information, green for success, amber for warning and red for error.
Tint backgrounds and borders with the corresponding status color. Keep rich payment instructions in the normal foreground.
Use an extra-small ghost button with a cross and accessible name “Close” only where specified below.

These dimensions come from Kit in logical pixels. The menu follows this order. Only the current size has a check.

| Size | Horizontal padding | Vertical padding | Icon gap |
| --- | ---: | ---: | ---: |
| XSmall | 12 | 6 | 6 |
| Small | 12 | 8 | 6 |
| Medium | 16 | 10 | 12 |
| Large | 20 | 14 | 12 |

## Default

[Light](../../../../design/explorer-review/reference/light/03-alert.jpg) · [Dark](../../../../design/explorer-review/reference/dark/03-alert.jpg)

“Default” at y 195–207 precedes “Title, icon, and rich text content.” at y 218–229.
The frame spans y 243–396. One neutral card spans y 260–379.
Place Info beside “Workspace settings saved”. Put “Your workspace is ready for the team.” below the title.
Show two indented bullets without clipping. Emphasize only “12 members” in the first bullet.

- **12 members** have access
- Billing remains with the workspace owner

## Variants

[Light](../../../../design/explorer-review/reference/light/03-alert.jpg) · [Dark](../../../../design/explorer-review/reference/dark/03-alert.jpg)

“Variants” at y 440–452 precedes “Info, success, warning, and error states.” at y 463–474.
The frame spans y 488–907. Stack four rounded cards with 12 clear pixels between borders (`gap_3`).
Keep the first three cards equal in height. Allow the error list to increase the last height.

| Vertical range | Leading icon and state | Title | Body in reading order |
| --- | --- | --- | --- |
| 505–572 | Info, information, trailing Close | Scheduled maintenance | Maintenance starts Friday at 22:00 UTC. |
| 585–652 | CircleCheck, success | Transfer submitted | The transfer is queued and usually settles within one business day. |
| 665–732 | TriangleAlert, warning | None | Two teammates still use recovery codes generated more than a year ago.<br>Ask them to generate a fresh set in Security settings. |
| 745–890 | CircleX, error | Unable to process your payment. | Please verify your billing information and try again. |

Under the payment body, indent three bullets in order. Keep the recovery line break.
Closing maintenance leaves the same card and control in place. Reject any new message.

- Check your card details
- Ensure sufficient funds
- Verify billing address

## Banner

[Light](../../../../design/explorer-review/reference/light/03-alert.jpg) · [Dark](../../../../design/explorer-review/reference/dark/03-alert.jpg)

“Banner” at y 952–963 precedes “Full-width and closable alerts.” at y 974–983.
The frame spans y 999–1289. Use square corners, no titles and eight clear pixels between strips (`gap_2`).
Center icons and text vertically. Each message fits one line at the reference width.

| Vertical range | Leading icon and state | Message |
| --- | --- | --- |
| 1016–1060 | Info, neutral, trailing Close | Reporting is read-only while the nightly ledger closes. |
| 1069–1113 | Info, information | A new desktop update will install after you restart. |
| 1122–1166 | CircleCheck, success | All 1,284 records finished importing. |
| 1175–1219 | TriangleAlert, warning | Your API key expires in 6 days. Rotate it before August 19. |
| 1228–1272 | CircleX, error | Live updates are disconnected. Changes may be delayed. |

After Close, remove reporting and its control. Move the update into the first position. Preserve the other messages and their order.

## Custom icon

[Light continuation](../../../../design/explorer-review/reference/light/03-alert-page2.jpg) · [Dark heading only](../../../../design/explorer-review/reference/dark/03-alert.jpg)

“Custom icon” at y 1333–1345 precedes “Custom icon and long content.” at y 1356–1367 in the top view.
On the continuation, these move to y 1157–1169 and 1180–1191.
The frame spans y 1205–1329. One neutral rounded card spans y 1222–1312.
Place Calendar beside “Two events overlap by 30 minutes”. Use no warning triangle or close control.
Wrap the following text on two lines at the reference width. Align both lines with the title.

> The quarterly planning review overlaps with the APAC operations call.<br>
> Move one event or invite another owner before sending the agenda.

## Compare the painted status colors

Repeat these steps in Local and signed Server modes. Use the [light top](../../../../design/explorer-review/reference/light/03-alert.jpg) and [dark top](../../../../design/explorer-review/reference/dark/03-alert.jpg) separately.

1. Open Alert in English at Medium. Match the reference window size. Start at the top before closing anything.
2. Capture the window. Match the three frame starts at y 243, 488 and 999.
3. Inspect the following samples at x 900. Read the outline at the listed row and the fill eight pixels below it.
4. Compare red, green and blue (RGB) channels in the same theme. The table gives measured compressed image values.
5. Magnify the leading symbols at x 441–456. Inspect the strokes between 12 and 32 pixels below each listed row.
6. Compare each card with its matching strip. Reject neutral, swapped or missing tints, broken outlines and incorrect glyphs.
7. Check that the reporting strip uses neutral Info and a trailing cross. Compare that icon with the colored update icon.
8. Close maintenance. Verify the same strokes, outlines and fills remain. Close reporting and check the four surviving strips again.
9. Reopen a fresh example. Scroll down 176 pixels and compare the [continuation](../../../../design/explorer-review/reference/light/03-alert-page2.jpg) in light mode.
10. Save both theme captures per mode. Record the sampled values and each discrepant row.

| Card or strip | Row | Light fill | Light outline | Dark fill | Dark outline | Stroke |
| --- | ---: | --- | --- | --- | --- | --- |
| Maintenance | 505 | 245,250,253 | 197,216,223 | 15,19,20 | 44,59,66 | Blue Info |
| Transfer | 585 | 246,252,248 | 199,221,208 | 17,19,18 | 47,60,53 | Green CircleCheck |
| Recovery | 665 | 251,252,244 | 236,225,205 | 19,20,12 | 70,65,46 | Amber TriangleAlert |
| Payment | 745 | 253,247,247 | 218,198,197 | 20,16,15 | 62,46,46 | Red CircleX |
| Reporting | 1016 | 255,255,255 | 225,225,225 | 13,13,13 | 34,34,34 | Neutral Info |
| Update | 1069 | 245,250,253 | 197,216,223 | 15,19,20 | 44,59,66 | Blue Info |
| Import | 1122 | 246,252,248 | 200,220,209 | 15,19,18 | 46,61,54 | Green CircleCheck |
| Expiry | 1175 | 254,251,244 | 236,225,203 | 22,19,14 | 68,65,46 | Amber TriangleAlert |
| Disconnected | 1228 | 253,247,247 | 219,197,199 | 20,16,15 | 61,47,46 | Red CircleX |

Kit uses the status foreground for the icon. It mixes the status color with transparent white for both surfaces.
The fill uses a factor of 0.04. The outline uses 0.3.
The desktop checks sample the Medium padding before each colored icon. They use the strip fills as references for both groups.
They allow three channel levels of variation and check the color direction. Gray fails each colored sample.
The observer uses whole percentages of the window. This grid cannot reliably select a one-pixel outline or a thin stroke.
It accepts either theme palette. Check theme consistency and neutral reporting manually.

## Failure checks and evidence limits

Reject missing, extra or reordered rows, symbols, controls and sections.
Reject page-wide cards, unequal side margins, misaligned columns, wrong padding, overlaps and clipped bullets.
Reject a stale size label, multiple checks or a reporting strip that reappears after maintenance closes.

The desktop observer reads names, roles, checked states and element bounds.
Inspect the actual glyphs, list marks, font size, weight, colors, border width, corners and fills in captures.
Also check frame edges, exact padding, clipping, line breaks, scroll movement and the fixed header in captures.
The observer cannot prove an internal callback count or focus retention. Use the base checks for those results.
No dark continuation or alternate size capture exists here. Record these comparisons as open.

## Glossary

- RGB means red, green and blue.
- UTC means Coordinated Universal Time.
- API means application programming interface.
- APAC means Asia Pacific.
