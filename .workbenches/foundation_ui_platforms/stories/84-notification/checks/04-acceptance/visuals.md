# Notification visual checks

## Measured Kit pixels

Both light images measure 1141 × 1399 pixels. Measure from the top left. Allow for compressed edges.
The first image shows the title at x 271 and y 61–78. Its description starts at y 99.
The right-aligned toolbar spans about x 867–1124 at y 164.
Join two small outline buttons with one divider. Show “Placement: TopRight” before “Max items: 10”.
The second image keeps the header. Unique continues at y 164. Keyed through Lifecycle move up about 568 pixels.

Apply these rules to every row. Left-align medium headings and smaller muted descriptions at x 271.
Center controls inside white boxes with thin light gray rounded outlines from x 271 to about 1124.
Allow about 16 pixels on the right. Standard boxes span 66 pixels with 32 pixel controls and about 16 pixels above and below.
Leave 16 pixels between controls unless the row specifies another gap. Use dark labels on white outline buttons.
Use no button icons. Types and Title and description use tinted cyan, green, amber and red buttons in order.
Reject extra controls, missing rows, clipped labels, unequal vertical padding, displaced centers and horizontal overflow.
At narrower widths, center wrapped groups. Scroll vertically to review the lower rows.

Each row lists heading ink start, description ink start, box vertical extent, button center height and horizontal button extents.
The last column describes action states from source. Neither image shows an active notice.

| Section in order | Description | Controls in order | Measured pixels | State and exceptions |
| --- | --- | --- | --- | --- |
| [Default](../../../../design/explorer-review/reference/light/48-notification.jpg) | Show a short message. | Show Notification | 191 / 215 / 239–304 / 272 / 630–765 | Plain body only. Reject any title or type icon. |
| [Types](../../../../design/explorer-review/reference/light/48-notification.jpg) | Use semantic treatments for common outcomes. | Info, Success, Warning, Error | 345 / 368 / 392–457 / 425 / 551–595, 612–686, 703–776, 793–844 | Use the four semantic colors and symbols below. Reject titles. |
| [Title and description](../../../../design/explorer-review/reference/light/48-notification.jpg) | Pair a concise title with supporting detail. | Info, Success, Warning, Error | 497 / 521 / 545–610 / 578 / 551–595, 612–686, 703–776, 793–844 | Repeat the four color treatments. Pair each symbol with its own title and detail. |
| [Unique](../../../../design/explorer-review/reference/light/48-notification.jpg) | Replace duplicate notifications by type. | Unique Notification | 650 / 674 / 698–763 / 731 / 624–770 | Repeat the trigger. One Info notice becomes newest. |
| [Keyed](../../../../design/explorer-review/reference/light/48-notification.jpg) | Keep separate unique notifications with keys. | A Notification, B Notification | 804 / 827 / 851–916 / 884 / 582–691, 704–813 | Use a 12 pixel gap. Repeating A or B replaces only that key. Both use Info. |
| [Action](../../../../design/explorer-review/reference/light/48-notification.jpg) | Add an inline action to the notification. | Notification with Title | 956 / 980 / 1004–1069 / 1037 / 618–777 | Keep Retry inside the plain notice at the trailing edge. It closes the notice. |
| [Lifecycle](../../../../design/explorer-review/reference/light/48-notification.jpg) | Handle body clicks and close events independently. | Click vs Close | 1109 / 1133 / 1157–1222 / 1190 / 641–753 | Use Info. Hover reveals Close. Body and Close both dismiss. Only the body invokes the click handler. |
| [Placement per notification](../../../../design/explorer-review/reference/light/48-notification-page2.jpg) | Override the global placement for a single notification. | TopLeft, TopCenter, TopRight, LeftCenter, RightCenter, BottomLeft, BottomCenter, BottomRight | 694 / 718 / 742–855 / 775, 823 / 329–400, 417–506, 523–602, 619–709, 726–825, 842–936, 953–1065 then 646–748 | Wrap after BottomCenter at this width. Center BottomRight alone. Use Info and preserve the global setting. |
| [System notification](../../../../design/explorer-review/reference/light/48-notification-page2.jpg) | Deliver to the OS notification center; click the system notification to refocus the app. macOS shows them only when running from a bundled .app; Windows requires cx.set_app_identity(). | System only, In-app and system | 895 / 919 and 934 / 958–1023 / 991 / 568–668, 685–827 | Wrap the description to two lines. Only the second action shows an Info card in the application. |
| [Custom content](../../../../design/explorer-review/reference/light/48-notification-page2.jpg) | Render application-owned notification content. | Show Custom Notification | 1064 / 1087 / 1111–1176 / 1144 / 603–792 | Show the introduction and three Markdown bullets. The last bullet contains the link. No icon. |
| [Manual close](../../../../design/explorer-review/reference/light/48-notification-page2.jpg) | Keep a notification visible until it is dismissed. | Show, Dismiss All | 1216 / 1240 / 1264–1329 / 1297 / 615–672, 689–780 | Keep the plain notice until dismissal. Preserve an unrelated persistent notice. |

## Source dimensions and states

[Story layout](../../research/01-source.md) uses centered wrapping rows with gap_4 and a nested gap_3 for Keyed.
Kit hides horizontal overflow. Use the theme large radius. Join only the inner corners of the toolbar.
The stack width is 382 logical pixels. Leave 16 pixels at either side and the bottom.
At the top, add the 34 pixel title bar to the 16 pixel margin. Center the stack on the other axis for center anchors.
Use the popover background, one theme border, large radius and shadow. Apply px_4, py_3p5 and gap_3.
Align Info, CircleCheck, TriangleAlert and CircleX with the first line in information, success, warning and danger colors.
Use small text with line height 1.25 times the root font size. Use semibold titles and regular messages.
Keep the body inside the card. Hover reveals the small Close icon at the top trailing corner.
Allow 400 milliseconds for entry and 200 for exit. Compare settled states.

## Evidence still required

Use [the scenarios](../../features/03-story.md#scenarios) for exact messages. Compare both modes against both images.
Check actual glyph paths, fills, borders, font weights, radius, shadow, padding and clipping in captures.
Check hover, focus, timing, callback counts, link destination, system delivery and refocus on a supported host.
The window driver reads accessible names and bounds. It cannot verify these details or scroll to hidden controls.
Record any inaccessible controls as gaps. No dark capture or open card capture is available.

## Cross-check both scroll positions

Use the [first image](../../../../design/explorer-review/reference/light/48-notification.jpg) and the [second image](../../../../design/explorer-review/reference/light/48-notification-page2.jpg).
At native size, measure the first and last border rows, inclusive. Ignore the shadow.
Default occupies rows 239–304. Keyed occupies 851–916, then 283–348.
Action moves from 1004–1069 to 436–501. Lifecycle moves from 1157–1222 to 589–654.
Each moves up 568 pixels. The title and description remain fixed.
Reject a moving header, a missing second placement row or an extra group after Manual close.

## Measured light button colors

Read red, green and blue (RGB) channels in the first image. Coordinates start at zero.
Sample the median of columns x + 3 through x + 8 and rows y − 9 through y + 9.
Use y 425 for Types and y 578 for Title and description.

| Button | Left x | Types RGB | Title and description RGB | Notice icon and theme color |
| --- | --- | --- | --- | --- |
| Info | 551 | 203, 236, 245 | 203, 236, 245 | Info, information |
| Success | 612 | 209, 241, 218 | 209, 241, 218 | CircleCheck, success |
| Warning | 703 | 249, 240, 201 | 249, 239, 203 | TriangleAlert, warning |
| Error | 793 | 248, 214, 213 | 248, 214, 213 | CircleX, danger |

The desktop test samples the inner left edge of each button in light mode.
It permits eight channel levels for compression and rounding. Warning uses the rounded midpoint of both samples.
Reject reused or exchanged colors. These samples describe button fills only.
For each row, activate one button at a time. Capture the settled notice before five seconds.
Compare the first-line symbol and its foreground with the matching theme color in the table.
Reject a tinted square without the glyph, the wrong glyph or a symbol beside the second line.

## Manual card and stack measurements

Use both modes at the default 16 pixel root font size. Convert display pixels to logical pixels using the display scale.
The [card source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/notification.rs#L405-L489) defines the inner spacing.
The [stack source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/toast.rs#L366-L412) defines the offsets.
The [motion defaults](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/toast.rs#L44-L55) set the gap and overlap.

1. Open Default. Keep the pointer away. Wait for the 400 millisecond entry transition.
2. Measure the outside border, excluding the shadow. Expect 382 by 50 logical pixels for one line.
3. Check the one pixel border, 16 horizontal padding, 14 vertical padding and 20 pixel line height.
4. Check a 17 pixel leading inset and a first-line center 25 pixels below the top edge.
5. Dismiss the notice. Repeat with each placement button separately. Keep a different global placement.
6. Check 16 pixels from the named side or bottom and 50 from the top for top placements.
7. For center placements, align the other axis with the window center. Reject shifts over one logical pixel.
8. Restore TopRight. Choose A then B quickly. Keep the pointer and keyboard focus outside the stack.
9. B stays at the anchor. A starts 14 pixels lower and 9.55 pixels farther inward on each side.
10. Hover the stack. Wait for motion to stop. Both cards become 382 pixels wide.
11. Measure 14 clear pixels between B’s bottom border and A’s top border. Reject overlap or reversed order.
12. Move away. Repeat with keyboard focus inside the stack. Expect the same expanded gap.
13. Repeat at BottomRight. B stays 16 pixels above the bottom. A expands upward with the same gap.

The driver infers the card origin from the leading icon or plain body. It checks the collapsed A and B offsets.
Only a capture verifies the outside border, expanded gap, keyboard expansion, shadow and actual icon colors.
