# Radio visual checks

[Original light Kit capture](../../../../design/explorer-review/reference/light/55-radio.jpg) · [Source evidence](../../research/01-source.md)

## Measurement key

The image measures 1141 × 1399 pixels. Coordinates start at the upper left.
Frame ranges include both edges. Text and circle anchors give approximate image pixels, including the window frame.
Text anchors locate visible ink. They do not measure font sizes.
Compare relative alignment when the host frame changes.
The separate source dimensions use logical pixels at a 16 pixel root font.

## [Radio and size toolbar](../../../../design/explorer-review/reference/light/55-radio.jpg)

- The white page starts at horizontal position 255. Content spans 271 to 1124 with 16 pixel side margins.
- The bold, dark Radio title starts near (271, 61). The grey sentence “Choose one option from a set.” starts near (271, 100).
- A thin pale rule crosses the page at height 135. One white rounded button spans (1020, 152) to (1124, 175).
- Its fine grey outline surrounds the dark “Size: Medium” caption. No leading icon or arrow appears.
- Reject four exposed size buttons, a second selector, a left-aligned selector or a clipped caption.
- Open the menu. Expect XSmall, Small, Medium and Large in order. Only the current size has a check.
- The [toolbar source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L612) defines these choices. The capture shows the closed state.

## [Delivery](../../../../design/explorer-review/reference/light/55-radio.jpg)

- The first grey heading “Delivery” starts near (271, 192). Its smaller grey description starts near (271, 215).
- Read “Choose one option from a clearly described set.”
- The white box spans (271, 239) to (1124, 404). Its fine grey outline has rounded corners.
- The first and last circles leave about 18 and 36 pixels above and below them respectively.
- Each label starts near horizontal position 562. Each smaller grey note starts directly below its label.
- Compare these image anchors in order. The first column gives circle centres.

| Centre | Label | Note and approximate top |
| --- | --- | --- |
| (546, 265) | Standard delivery | Arrives in 3–5 business days. (280) |
| (546, 313) | Express delivery | Arrives the next business day. (328) |
| (546, 361) | Store pickup | Unavailable for this order. (376) |

Standard delivery starts with a light Check inside a dark filled circle.
Express delivery has a thin grey ring and white centre. Both labels use dark text.
Store pickup has a faint ring and muted label. It stays clear after a click or Enter.
Choosing Express moves the Check down one row. Reject a second mark, a dot, shifted notes or truncated lines.

## [Billing cycle](../../../../design/explorer-review/reference/light/55-radio.jpg)

- The second grey heading “Billing cycle” starts near (271, 445), about 40 pixels below Delivery’s box.
- Read “Horizontal groups work for short, related choices.” in smaller grey type near (271, 468).
- The matching white outlined box spans (271, 492) to (1124, 542). Its height is about 31 percent of the first box.
- Circle centres lie near (546, 518), (674, 518) and (790, 518). Dark labels start near 562, 690 and 806.
- Read Monthly, Yearly and Lifetime in one row. Leave about 17 pixels above and below the circles.
- Only Yearly starts dark with a light Check. Monthly and Lifetime have empty grey rings.
- Choosing Lifetime moves the Check right. Reject a changed delivery choice, extra notes, wrap, clipping or unequal gaps.
- Reject missing, duplicate, reordered or additional choices and sections. The page below the second box stays empty.

## Source dimensions for both sections

[Story](../../research/01-source.md) · [Section wrapper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445) · [Radio paint](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/radio.rs#L178-L283)

- Centre each 320 pixel group inside its wider outline. Reject a 320 pixel outer outline.
- Use a 12 pixel vertical gap between full-width delivery rows. Distribute the remaining billing width equally between adjacent choices.
- The section wrapper uses a medium-weight title, a 4 pixel text gap and a 12 pixel muted description.
- It uses the theme’s large corner radius and hides horizontal overflow. Reject any hidden content.
- The wrapper has a 24 pixel bottom margin. The story adds a 12 pixel gap.
- Align each circular indicator with the first label line. Use a 1 pixel border and an 8 pixel horizontal gap.
- Stack each 12 pixel muted delivery note 4 pixels below its label. Use 1.25 times the text size for line height.
- Reject an incorrect diameter, square corners, stray icons or a missing Check after the selection settles.

| Size | Circle diameter | Label size |
| --- | ---: | ---: |
| XSmall | 12 | 12 |
| Small | 14 | 14 |
| Medium | 16 | 14 |
| Large | 18 | 16 |

## Compare disabled paint and the last row

Repeat these steps in Local and signed Server modes. Save one capture before input and another after input.

1. Open Radio in English with the light theme and Medium size. Move the pointer outside Delivery.
2. Confirm Standard and Yearly have Checks. Keep Express and Store pickup clear for the first comparison.
3. Compare label ink alone. Store pickup must look lighter than Express delivery and match the muted notes.
4. Compare ring edges separately. Both centres stay white. The pickup outline stays visible and lighter than Express.
5. Inspect the complete 854 × 166 Delivery frame. Count exactly three circles, three labels and three notes.
6. Follow “Unavailable for this order.” down to row 404. Reject another row, icon, divider or clipped fragment.
7. Check the space below that border. Only the Billing cycle heading and description precede its 854 × 51 frame.
8. Select Express, then click Store pickup. Confirm Express and Yearly retain their Checks.
9. Compare the pickup ring with clear Standard. The same contrast difference must remain after input.

### Measured light image contrast

Use the original image at native size. Convert the image to grey levels from 0 (black) to 255 (white).
For each rectangle, sort all pixels from darkest to lightest. Read the eleventh pixel to reduce single-pixel noise.

| Item | Inclusive columns | Express rows | Pickup rows | Express grey | Pickup grey |
| --- | --- | --- | --- | ---: | ---: |
| Label | 561–684 | 304–321 | 352–369 | 11 | 101 |
| Ring | 537–554 | 304–321 | 352–369 | 119 | 183 |

These values describe the compressed reference. Compare the order of darkness in new captures.
The [source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/radio.rs#L201-L214) halves the unchecked border opacity for disabled input.
The disabled label uses the muted foreground at [line 276](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/radio.rs#L270-L281).

## Evidence still required

The driver reads declared text colours, painted border colours and group bounds.
It cannot sample final glyph pixels or enumerate unnamed painted text. Use the steps above to verify both.

The desktop driver reads named bounds, text, checked states, focus, disabled states and painted rectangles.
It rejects a smaller circular rectangle at the centre of a ring. It cannot identify the painted Check path, its contrast or fade, or the focus outline from selection state.
Review glyph shape, exact colours, font weight, text baselines, section corners, border colour and actual clipping in captures.
Review button alignment, menu check artwork, extra unnamed content and section count separately.
Only the light Medium image exists here. Dark, focused, open-menu and other size comparisons remain open.
