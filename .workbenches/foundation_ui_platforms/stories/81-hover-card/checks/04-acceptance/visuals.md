# HoverCard visual checks

[Light Kit capture](../../../../design/explorer-review/reference/light/33-hovercard.jpg) · [Kit source](../../research/01-source.md) · [22 examples](../../features/03-story.md#scenarios)

## Measured image pixels

The image measures 1141 by 1399 pixels. Coordinates start at the top left. Measurements are approximate.
Allow two pixels for edge rounding in the desktop checks. This tolerance is a test choice.
The sidebar ends at x 254. The page starts at x 271 with a 16 pixel right margin.
The bold black “HoverCard” title starts near y 60. Its gray description starts near y 100.
“A hover card displays content when hovering over a trigger element, with configurable delays.”
A horizontal line at y 135 separates the page header from the examples.

Every heading starts at x 271. Medium gray headings sit above smaller gray descriptions.
Each white frame has a thin pale gray rounded outline. Each spans x 271 to 1125 and centers content at x 698.
Each heading starts about 48 pixels below the previous frame. Descriptions end about 16 pixels before the frame.
All eleven triggers use text alone. All cards start closed. Reject extra badges, arrows, icons, reset buttons and clipped or wrapped labels.

## Source dimensions and states

Kit requests 520 pixels for the first four inner groups and 640 for Position.
These values describe the inner layout. Measure the visible outer frames separately.
The story uses six spacing units between groups. Each section also adds six units below.
The following source conversions use four pixels per spacing unit at the reference scale.
Kit uses a rounded popover surface with foreground text, a shadow ring, 12 pixels of padding and hidden overflow.
The default top center anchor places content below the trigger with a four pixel gap.
Hover for 600 milliseconds to open. Leave both regions for 300 milliseconds to close, except in Timing.
Moving into a card keeps it open. Only Long Content scrolls. The capture shows no open cards.

## 1. [Default](../../../../design/explorer-review/reference/light/33-hovercard.jpg)

- Image. Heading y 156. “Shows supporting information without changing the current view.” Frame y 203–260.
- Center “Hover over me” at (698, 232). Use small primary text without an outline or underline.
- Source. Stack “This is a hover card” above “You can display rich content when hovering over a trigger element.”
- Use 450 pixels of content width and a four pixel gap. Use a small semibold title and small muted body.

## 2. [Rich Content](../../../../design/explorer-review/reference/light/33-hovercard.jpg)

- Image. Heading y 312. “Cards can contain avatars, typography, and structured details.” Frame y 359–419.
- Center “Hover over @huacnlee to see their profile” near y 389. Underline only the account. Keep both spaces.
- Source. Use a 320 pixel row. Align the portrait and text at the top with a 12 pixel gap.
- Load the portrait from `https://avatars.githubusercontent.com/u/5518?s=64`. Reject initials or a missing portrait.
- Stack semibold “Jason Lee”, small link-colored “@huacnlee” and “The author of GPUI Component.”
- Use four pixel gaps and four extra pixels before the last line. Crossing into the profile preserves its bounds.

### Check the account underline

The [Kit link style](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/link.rs#L80-L97) applies to the account alone.
The desktop checks measure the three text regions and test their hover behavior.
The desktop driver cannot read painted text decorations. Inspect the underline separately in each mode.

1. Open HoverCard in the light theme at 1141 by 1399 pixels. Move the pointer outside Rich Content.
2. Capture the closed page. Compare it with the [original Kit image](../../../../design/explorer-review/reference/light/33-hovercard.jpg) at the same scale.
3. Magnify the sentence without smoothing. Count from the top left, starting at zero.
4. Inspect x 549–846 and y 382–397. These inclusive limits cover the visible text and decoration.
5. Find the continuous one pixel line at y 397 from x 631 through 710. It spans 80 pixels.
6. Reject a missing, broken, doubled or extended line. Check both spaces and both plain text runs.
7. Ignore the isolated tail of the letter “p” in “profile” near x 804. It forms no continuous line.
8. Hover over “Hover over” and then “to see their profile” for 601 milliseconds each. Expect no card.
9. Hover over “@huacnlee”. Check the pointer cursor and darker underline before the card opens at 600 milliseconds.
10. Record the mode, capture, line endpoints and any difference. Keep external signed Server evidence separate.

Kit uses half the link color opacity for the idle underline. Hover uses full opacity and 80 percent text opacity.
These hover colors come from source. The image establishes only the idle appearance.
The desktop checks use exclusive right bounds. The account spans x 631 to 711 with width 80.

## 3. [Long Content](../../../../design/explorer-review/reference/light/33-hovercard.jpg)

- Image. Heading y 471. “Bound the body and give the overflow one scroll owner, so a long card keeps its footprint.”
- Frame y 518–605. Center the underlined “Hover for documentation” near y 549.
- Center the smaller muted “Scroll inside the card for the rest” near y 579. Source gap is eight pixels.
- Source. Use one vertical scroll area, 440 pixels wide and at most 180 pixels high. Separate blocks by eight pixels.
- Use small monospace text for the signature and small muted text for paragraphs.
- Use smaller monospace code on a rounded muted surface with eight pixels of padding.
- Keep four pixels between muted “See” and the “API reference” link. The link starts below the visible area.
- Scroll to the link. Reject page movement, card growth, lost content or a visible signature at the end.

Compare the six blocks in order with this Kit text.

```text
pub fn open_delay(self, delay: Duration) -> Self

Sets how long the pointer must rest on the trigger before the card opens, and how long the card stays open once the pointer leaves.

let card = HoverCard::new("account")
    .open_delay(Duration::from_millis(300))
    .close_delay(Duration::from_millis(150));

The open delay is cancelled when the pointer leaves the trigger early, so a pointer passing over the trigger never flashes the card. Both delays default to the presentation in the theme.

A long card keeps the same footprint as a short one: bound the body and let it scroll. Extending the card instead pushes it past the window edge, where the shell clips it and the reader cannot reach the rest.

See API reference
```

## 4. [Timing](../../../../design/explorer-review/reference/light/33-hovercard.jpg)

- Image. Heading y 657. “Open and close delays can match the interaction context.” Frame y 704–770.
- Two white buttons have rounded pale outlines and small black labels. Both span y 721–753 with a 16 pixel gap.
- “Fast Open (200ms)” spans x 537–684. “Slow Open (1000ms)” spans x 700–857.
- Source. Show small text “This hover card opens after 200ms” or “This hover card opens after 1000ms”.
- Close after 100 or 500 milliseconds respectively. Leaving Slow after 300 milliseconds cancels opening.

## 5. [Position](../../../../design/explorer-review/reference/light/33-hovercard.jpg)

- Image. Heading y 822. “Content can anchor to each side of its trigger.” Frame y 869–983.
- Center each row separately. Use the same button treatment as Timing. Both gaps measure 16 pixels.
- At y 886–918 place Top Left, Top Center and Top Right at x 555–630, 646–740 and 756–840.
- At y 934–966 place Bottom Left, Bottom Center and Bottom Right at x 520–619, 635–752 and 768–876.
- Source. Prefix each exact button label with “Positioned at ” in small text.
- Align left edges, centers or right edges. Top cards sit below their buttons. Bottom cards sit above.
- Reject reversed sides, overlapping edges, wrong gaps and a grid that stretches all buttons to equal widths.

## Manual comparison still required

Reject missing or additional sections, controls, portraits and lines. Inspect every frame for displaced or oversized content.
The named desktop checks cannot count unnamed siblings or detect nested decorative icons.
Inspect the underline extent, pointer cursor, font family, weight, text size, line wrapping and paint colors.
Check outline thickness, corner radii, shadows, padding, actual portrait pixels, scrollbar paint and clipping.
Check for brief flashes between clock samples. Check actual action counts separately.
No dark or open Kit capture exists in this reference set. Those comparisons remain open.
