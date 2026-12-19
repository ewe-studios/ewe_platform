# MessageScroller visual comparison

Use the [Kit story and component](../../research/01-source.md) and the [exact English descriptions](../../features/03-story.md#scenarios).
Each reference is 1141 × 1399 pixels. The origin is the upper left corner.
Measured text ranges describe visible ink. Border positions are approximate because the images use compression.
Do not convert these measurements to application units.

## Shared layout from Kit

A root em (rem) equals the root font size. A spacing step is one quarter rem.
The page stacks seven groups with four spacing steps between groups.
Each group has six steps of bottom margin. Its centered content has a maximum width of 45 rem.
Left-align the medium title above an extra-small muted description with one step between them.
Center the action row above the frame. Use two steps between actions and three steps between vertical children.
Clip horizontal overflow at the rounded group outline. Limit each frame to the available width.

Use a white light-theme surface, dark foreground, pale border and gray secondary text.
Standard previews measure 26 × 19 rem. Use a one-pixel border, theme radius `2xl`, four steps of padding and a bottom fade.
Clip rows at the frame edges. Keep the scrollbar on the right.
Kit shows the bottom fade only above the live edge. Neither capture proves its active appearance.
The fade covers the full viewport width and the last three rem of its height.
The 180-degree gradient runs from transparent to opaque surface color over that band.
The visibility transition takes 200 milliseconds. Keep the scrollbar and jump control above the fade.
Align muted sent bubbles right and unfilled received text left. Omit names and avatars.
The default jump button shows ArrowDown in a round bordered square with tooltip “Jump to latest”.
Center it one rem above the bottom when fully visible. Hide it at the end.

Preview row N reads “Conversation message N”. Rows 1, 5, 9, 13 and 17 use this longer text instead.
“Message N wraps across more than one line to keep virtual-row measurement realistic.”
Every third row is sent. Other rows are received unless the section specifies a different script.

## Measured page anchors

Both views show “MessageScroller” at x 272–452 and y 61–82.
The description starts at x 272, y 99. The divider sits at y 135.
Group outlines span approximately x 271–1124. Their center is near x 698.
The second image retains the page heading while the examples scroll.

## 1. Conversation

[First image](../../../../design/explorer-review/reference/light/46-messagescroller.jpg).
The heading starts at (272, 156). The group spans y 203–871.
Action text spans y 230–243. The chat spans approximately x 506–889 and y 264–823.
The status spans y 841–851.
The composer surface spans approximately x 527–868 and y 719–802.
The dark Send circle spans x 829–860 and y 763–794. Its bounding square measures 32 × 32 pixels.
The right and bottom gaps each measure 29 pixels from the chat edges and eight from the composer edges.
Kit supplies one border pixel, five outer spacing steps and two inner steps on both sides.
Reject negative gaps, a clipped circle or an off-center ArrowUp.

Kit places Append, Prepend history and Scroll to unread above a 24 × 35 rem card with radius `4xl`.
Use five steps of padding in the header and list. Separate the header with a bottom border.
Stack semibold “New Chat” above small muted “How can I help you today?” on the left.
Place the round outlined RotateCw action on the right. Its tooltip reads “Reset conversation”.
Keep only the list scrollable. Use the eight alternating rows in `conversation_script` in source order.
The captured tail clips row five and shows rows six through eight.

1. I'm building a chat for our app and the scroll behavior is driving me nuts. Every time the AI streams a reply, the whole thread jumps around.
2. That's the classic streaming scroll problem. Render the rows with MessageScroller — it follows the tail while the reader sits at the live edge, so streamed tokens land in place instead of shoving the thread around.
3. Okay, but what happens when someone scrolls up to re-read an older answer? I don't want to yank them back down.
4. You won't. Scrolling up releases tail following, so the reading position is preserved while new rows keep arriving below.<br><br>A jump-to-latest button appears once the reader leaves the tail; one click returns to the newest row and resumes following.
5. And loading older history when they reach the top?
6. prepend inserts the earlier rows while the row the reader is on stays anchored in place — no jump to the top, no lost context.
7. Last one — does it handle rows that change height while streaming?
8. Yes. Remeasure just the growing row and the list keeps its anchor, so streamed markdown, images, and expanding content stay stable.

Place the “Unread” separator three steps above the original fifth message.
Prepend inserts “Earlier history 1” through “Earlier history 5”. Append initially adds “New message 9”.

Inset the muted rounded composer five steps from the sides and bottom. Use two steps of internal padding.
Show “Write a message…” above the bottom-right dark circular Send action with light ArrowUp.
Center the extra-small muted “Following tail: true · Scrolled up: false” below the card.
Reading history reverses both values. Reject a moved header, duplicate send or displaced unread boundary.

## 2. Streaming responses

[First image](../../../../design/explorer-review/reference/light/46-messagescroller.jpg).
Heading ink starts at (272, 916). The outline starts at y 963. Action text spans y 991–1002.
The standard preview spans approximately x 490–905 and y 1024–1327. Status text spans y 1345–1355.

Use Stream response, outlined Stop, Expand response and ghost Reset in a wrapping row.
Initially disable Stop and Expand response. Disable start and expansion while streaming.
Show six preview rows followed by the sent question “How does streaming preserve my position?”.
The image shows rows four through seven. Center the muted extra-small status below the frame.
Idle reads “Idle · scroll upward before streaming to preserve reading position”.
Active reads “Streaming · existing row is remeasured as each token arrives”.
Replace “Preparing response…” with the first word after 110 milliseconds. Add one word per interval.
The complete response reads as follows.

> The virtual list follows new content while you remain at the live edge. Scroll upward during this response and your reading position stays in place until you choose to return to the latest message.

Expand appends this paragraph after a blank line.

> Expanded details demonstrate how images, Markdown, and progressive content can change an existing row without replacing its identity.
Reject a second growing row, extra continuation button or moving first row while reading history.

## 3. Loading earlier messages

[Second image](../../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg).
Only the lower preview appears. Row ten starts near (508, 139). The preview ends at y 432 and group at y 449.
Rows ten through fourteen include right-aligned row twelve and wrapped row thirteen.

Kit centers Load five earlier and outlined Scroll to oldest above a standard preview with fourteen rows.
Insert “Earlier saved message 1” through “Earlier saved message 5” before the original first row.
Reject a shifted reading position or a jump to the old first row after insertion.

## 4. Jumping to messages

[Second image](../../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg).
Heading ink starts at (272, 494). The group spans y 541–922. Action text spans y 569–581.
The standard preview spans approximately x 490–905 and y 602–905.
The tail clips row fourteen. Rows fifteen and eighteen align right. Rows sixteen and seventeen align left.

Use First message, Message 9 and outlined Latest above eighteen rows.
Target rows one, nine and eighteen. Reject movement in history or streaming.

## 5. Empty conversation

[Second image](../../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg).
Heading ink starts at (272, 967). The group spans y 1014–1315. Action text spans y 1041–1054.
The frame spans approximately x 490–905 and y 1075–1298. The text starts at y 1167 and y 1197.

Kit uses the standard border and radius at 26 × 14 rem.
Center Add first message above the frame. Center both lines vertically and horizontally with a one-step gap.
Use semibold “No messages yet” and small muted “Send a message to start the conversation”.
Replace both lines with one sent row, “A first message replaces the application-owned empty state.”
Change the action to Clear conversation. Reject a remaining hint, jump target or second row.

## 6. Custom jump button

[Second image](../../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg).
Only the heading starts near (272, 1360). No frame measurement is available.

Kit pairs Reveal jump button with small muted “Hidden” to its right.
Use a standard eighteen-row preview with four extra steps below each row.
Reveal moves to the first row and changes the status to “Visible”.
Use a small outlined Latest button with ArrowDown, large theme radius and tooltip “Return to the latest message”.
Keep the default bottom alignment. The transition takes 350 milliseconds.
Reject an icon-only action, permanent button or missing return to row eighteen.

## 7. Application-owned controls

[Second image, preceding section only](../../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg).
Neither image shows this group. All dimensions and states come from Kit source.

Place Scroll to first and outlined Jump to latest above a standard eighteen-row preview.
Disable Jump to latest at the end. Enable it after Scroll to first.
Keep the bottom fade. Remove the built-in arrow and scrollbar.
Reject either extra control or a change to the navigation list.

## Remaining visual checks

Compare both delivery modes manually. Reject wrong sizes, shifted centers, uneven gaps, missing sections or extra controls.
Inspect font weights, line breaks, exact colors, border widths, corner radii, fades, scrollbars and clipping.
Check tooltip text, hover states, disabled contrast, transition timing and text occlusion during motion.
Check narrow widths, toolbar wrapping, dark appearance and complete row order across virtual scrolling.
The two light images cannot verify those interactions or supply missing views.
Capture the history header, custom controls and application controls before claiming complete image agreement.

## Manual comparison for the Send control, fade and anchor

Repeat these steps locally and through the server. Record the mode, theme, scale and before-and-after images.

1. Open Conversation in light appearance at 1141 × 1399. Compare the first image at actual size.
2. Measure from the chat border to the dark Send circle. Check the two 29-pixel gaps and centered light arrow.
3. Hover over Send. Expect “Send”. Hover over RotateCw. Expect “Reset conversation”.
4. Scroll upward until a text line crosses the lower list edge. Record the transition with frame times.
5. After 200 milliseconds inspect the last three rem. Text fades to the surface from top to bottom.
6. Check the scrollbar and ArrowDown remain sharp above this band. The header and composer keep their positions.
7. Activate ArrowDown. After 200 milliseconds the gradient disappears. The last line stays legible.
8. Repeat with Application-owned controls using Scroll to first and Jump to latest. Expect the fade without either built-in control.
9. Repeat in dark appearance. Expect the dark surface color at the lower edge. Reject a white band.
10. Reset Conversation. Scroll until half of the first sent row remains above the top edge.
11. Mark the first visible line and the next reply relative to the viewport. Choose Prepend history.
12. Compare both marks before scrolling again. Neither moves. Scroll up to confirm five inserted rows in order.

The paint check compares the light gradient and bounds after settling. It cannot prove layering, intermediate opacity or glyph sharpness.
The partial-row check measures rectangles. Compare the visible text manually to detect changed line wrapping within an unchanged rectangle.
