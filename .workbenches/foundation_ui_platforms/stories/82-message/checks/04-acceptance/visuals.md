# Message visual comparison

Use the [English headings and descriptions](../../features/03-story.md#scenarios) verbatim, in table order.
The page title is “Message”. Compare Local and signed Server separately at the same scroll position.

## Measured image pixels

All three originals measure 1141 × 1399 pixels. Count from the top left, with x increasing right and y increasing down.
The vertical ranges below locate visible ink or horizontal frame edges. They do not measure the layout boxes of individual letters.
The section outlines run from approximately x 271 to 1124. The message column runs from approximately x 358 to 1037.
This leaves about 87 pixels on each side inside the outline. The column occupies about 80 percent of the frame.
The first four sections share anchors in both themes. The continuation uses a new vertical origin.
Do not compare these pixel values directly with a resized window.

### Bubble samples in the original images

Read the [Light](../../../../design/explorer-review/reference/light/45-message.jpg) and [Dark](../../../../design/explorer-review/reference/dark/45-message.jpg) images at native resolution.
Each triple gives red, green and blue (RGB) values from one interior pixel.
The horizontal ranges include the painted bubble edge. The y ranges measure the vertical cross section at the sample x.
Rounded corners shorten some cross sections. Image compression can change edge pixels.

| Bubble | Approximate x range | Sample (x, y) | Light y | Dark y | Light RGB | Dark RGB |
| --- | --- | --- | --- | --- | --- | --- |
| Alice | 398–556 | 409, 267 | 245–284 | 245–285 | 244, 244, 244 | 35, 35, 35 |
| You | 768–997 | 777, 376 | 357–395 | 357–395 | 22, 22, 22 | 251, 251, 251 |
| Install failure | 358–753 | 365, 1234 | 1214–1250 | 1214–1250 | 243, 243, 243 | 34, 34, 34 |
| Failed response | 803–1037 | 810, 1324 | 1305–1341 | 1304–1342 | 250, 234, 234 | 46, 30, 30 |

At (300, 1324) the frame interior measures 255 per channel in Light and 13 in Dark.
The driver blends translucent fills over these reference backgrounds. It allows eight levels per channel for image compression and rendering differences.
For neutral bubbles each ink channel must differ by more than 100 levels in the expected direction.
These are comparison tolerances. Kit specifies theme colors, not these thresholds.

## Kit layout settings

Read [MessageStory](../../research/01-source.md), the section builder in `crates/story/src/lib.rs` and the Message and Bubble components.
A rem is the root font size. The column has a maximum width of 42.5 rem.
The desktop test uses a 16 pixel root size for a 680 pixel maximum, 32 pixel avatars and 12 pixel insets.
The section uses a medium weight heading and extra small muted description with `gap_1`.
Each example has one rounded outline, centered content and hidden horizontal overflow.
The section margin is `mb_6`. The page adds `gap_4`. The first five sections use `gap_5` between rows.
Use `gap_2` between the avatar and stack. Align their lower edges before the footer.
Use 0.625 rem between header, content and footer. Use `gap_1` between metadata items unless specified below.
Headers and footers use extra small muted text with `px_3` horizontal padding.
Normal bubbles use small text, `px_3`, `py_2`, `radius_2xl` and no outline.
Secondary bubbles use muted fill and secondary foreground. Muted bubbles use muted fill and normal foreground.
Primary bubbles use near black fill with light text in Light. Dark reverses the contrast.
Apply these rules to every section below. Show only the listed rows, icons and buttons.

## Alignment

[Light](../../../../design/explorer-review/reference/light/45-message.jpg) · [Dark](../../../../design/explorer-review/reference/dark/45-message.jpg)

Heading y 155–170, outline y 203–438. At left, stack “Alice” and “10:24 AM” on one line above “Can you review this?”.
Use a secondary bubble beside a round AL avatar at x 358–389. Put “Read” below the bubble.
At right, put “You” and “10:25 AM” above “Sure — I will send notes shortly.”.
The primary bubble spans about x 768–997. Put YO on its right and “Delivered” below the bubble.
Keep both messages on single lines. Reject swapped sides or centered status text.

## Avatar

[Light](../../../../design/explorer-review/reference/light/45-message.jpg) · [Dark](../../../../design/explorer-review/reference/dark/45-message.jpg)

Heading y 483–494, outline y 530–776. Use three left rows with bodies starting near x 398.
“Alice Chen” precedes the secondary “The sender image falls back to initials when unavailable.”.
Use the round portrait from `https://avatars.githubusercontent.com/u/5518?s=64`. Dark shows the portrait. Light shows a gray circle.
Check AC on image failure separately. “Jordan Park” precedes the muted “Initials remain available without an image.” beside JP.
The last secondary bubble reads “An empty avatar slot keeps grouped responses aligned.”.
Reserve the same width with transparent fill. Reject a third name, visible placeholder or shifted text.

## Header and footer

[Light](../../../../design/explorer-review/reference/light/45-message.jpg) · [Dark](../../../../design/explorer-review/reference/dark/45-message.jpg)

Heading y 820–832, outline y 868–1103. Place ST beside the left secondary bubble.
Use normal foreground for “Support” then muted “·” and “10:42 AM”.
“Your issue has been assigned to the team.” precedes “Read by 3 people”.
At right align “You · Just now”, the primary “Thank you for the quick update.” and “Delivered” to x 1037.
Disable both right metadata insets. Reject a reply avatar or any line break.

## Actions

[Light](../../../../design/explorer-review/reference/light/45-message.jpg) · [Dark](../../../../design/explorer-review/reference/dark/45-message.jpg)

Heading y 1148–1159, outline starts at y 1195. The bottom edge lies outside both views.
At left use muted “The install failure is coming from the workspace package.”.
Below it place three extra small ghost buttons with `gap_2` at y 1267–1278.
Use Copy, Heart and Star with tooltips “Copy message”, “Like message” and “Save message” in that order.
At right show “The response could not be sent.” with destructive text and destructive fill at 10 percent opacity in Light.
Use 20 percent in Dark. Put danger text “Failed to send” beside the extra small ghost text button “Retry” with `gap_2`.
Reject an icon on Retry, an extra action or a changed status after Enter.

## Attachment

[Light continuation](../../../../design/explorer-review/reference/light/45-message-page2.jpg)

The heading and upper preview lie above the crop. The outline ends at y 368.
Align a vertical image card from `https://pub.lbkrs.com/files/202503/vEnnmgUM6bo362ya/sdk.svg` to the right.
Place the primary “Can you use this image on the cover?” below it at y 184–224.
At left show AL beside the reply. Put secondary “Done. Here is the updated report.” above the horizontal file card.
Use a rounded single border, FileText, then “sales-dashboard.pdf” above muted “PDF · 2.4 MB”, then small ghost “Open”.
The file card ends near y 351. Ellipsize the title at this width. Keep the full underlying name.
Reject a clipped Open button, a Retry button, a progress bar or a second file.

## Multiple bubbles

[Light continuation](../../../../design/explorer-review/reference/light/45-message-page2.jpg)

Heading y 412–427, outline y 460–664. One AS avatar serves both left bubbles.
Start with “Assistant” and “Just now”. Use secondary “I reviewed the upload and message rendering paths.”.
Use `gap_4` then the wider muted bubble. Its first line ends with “alignment,” in the capture.
“Keep lifecycle state on the attachment, preserve the sender's alignment, and expose every action as an existing semantic Button.”
Place the extra small ghost “👍 2” near x 859–894 at the second bubble's lower right.
Its tooltip reads “Like this response”. Put “Response complete” at left below the text.
Reject a clipped second line, a reaction on the first bubble or a changed count.

## Group

[Light continuation](../../../../design/explorer-review/reference/light/45-message-page2.jpg)

Heading y 709–721, outline y 756–904. Use a full column group with `gap_2`.
Place “Alice” above the left secondary “I attached the draft.” with AL beside it.
Align secondary “The second page needs attention.” below at the same x with a transparent avatar slot.
Reject duplicate sender text, a paperclip or extra space for a second header.

## Custom style

[Light continuation](../../../../design/explorer-review/reference/light/45-message-page2.jpg)

Heading y 949–963, outline y 996–1129. Fill the column with a large radius surface at 35 percent muted opacity.
Use `p_3` padding and zero extra horizontal metadata padding. Align all text near x 370.
Show “System”, plain normal foreground “The conversation has been archived.” and “Just now” on separate lines.
Reject a nested bubble, inner border, icon or action.

## Ghost surface

[Light continuation](../../../../design/explorer-review/reference/light/45-message-page2.jpg)

Heading y 1173–1185, outline y 1221–1329. Use `gap_3` from header to body. Keep 0.625 rem before the footer.
At x 358 show “System” with “Just now”, then “The conversation has been archived.”, then “No further action required”.
Use small foreground body text. Keep the bubble transparent with no padding, radius or border.
Reject the custom surface inset, a separate timestamp row or a wrapped footer.

## Manual review of button ownership and paint

1. Open Message in English at 1141 × 1399. Select Light. Return the detail column to its top.
2. Compare the four frame tops at y 203, 530, 868 and 1195. Match the bubble edges and samples above.
3. Switch to Dark without scrolling. Check those same frame tops and samples. Reject any shifted row or unchanged primary contrast.
4. Check that Alice and the install message use light ink in Dark. The outgoing reply must use dark ink.
5. Scroll until both Actions footers fit. Check the first button starts 12 layout pixels inside the install bubble.
6. Measure 10 layout pixels below each bubble and 8 between adjacent controls. Retry ends 12 inside the failed bubble.
7. Hover Copy, Heart and Star separately. Expect only “Copy message”, “Like message” and “Save message”, respectively.
8. Move away after each hover. Reject a tooltip that remains visible or points to another button.
9. Start each [Tab example](../../features/03-story.md#scenarios) at its named source. Press Tab once. Check the single target ring.
10. Start each Enter example with its named button focused. Press Enter once. Check that the install message, failed response, document and clipboard stay unchanged.
11. Inspect the document row. Open belongs beside the filename. Reject any button on the cover preview.
12. Hover “👍 2”. Expect “Like this response”. Its right edge sits 12 layout pixels inside the second bubble.
13. Check the reaction extends 20 layout pixels below that bubble. Reject an overlap with “Response complete”.
14. Repeat in both themes and delivery modes. Save each capture, focus sequence and observed tooltip with its result.

The accessibility check reads buttons in order between each message and its next boundary.
Check each actual hover target separately. A button label cannot prove which tooltip the host paints.
The desktop fixture uses a taller window for geometry. Compare the original crop and scroll clipping manually.

## Checks that need separate evidence

Compare every section for extra or missing rows, order, width, margin, gap, baseline, color, corner radius and overflow.
Reject misplaced icons and different proportions even when the text matches.
The desktop driver reads named bounds, text, image keys, focus, the accessibility tree, clipboard, errors and link requests.
Inspect painted fonts, exact colors, outlines, transparent slots, image decoding, fallback initials, glyphs and ellipses separately.
Verify hover tooltip placement, focus rings, clipping while scrolling and any unnamed extra elements in captures.
Check transport logs separately for unintended requests. A stable view cannot prove the absence of network traffic.
Dark lacks the continuation. Neither theme shows the full Attachment heading and preview. Keep these image comparisons open.
