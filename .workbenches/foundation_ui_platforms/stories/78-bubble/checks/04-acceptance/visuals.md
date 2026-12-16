# Bubble · visual comparison

## Measurement key

Both original light captures measure 1,141 × 1,399 image pixels.
Measure from the top left of each image. The horizontal coordinate increases to the right.
The vertical coordinate increases down the page. Ranges include both end pixels.
The table uses approximate visible edges. Image compression and antialiasing soften those edges.
At other scales, compare the ratios and edge alignments. Keep each section in the same order.

The outer examples span horizontal pixels 271–1124. The centered message column spans 358–1037.
Its 680 pixels occupy about 80 percent of the 854-pixel outer frame. Each side has about 87 pixels of space.
In the first capture, Variants heading ink spans rows 156–168. Its description spans rows 178–188.
The section frame starts at row 203. Keep the smaller muted description below the heading and above the frame.

| Section and original capture | Measured image pixels | Compare appearance and state |
| --- | --- | --- |
| [Variants](../../../../design/explorer-review/reference/light/09-bubble.jpg) | Frame rows 203–601. Six filled or framed rows start at 220, 277, 334, 391, 448 and 505. Each measures about 41 high with a 16-pixel gap. Ghost text starts near 359,568. | Compare the seven sentences in the [examples](gallery.feature). Use small text and rounded corners. White on black precedes two light grays, darker tint, thin outline, red on pink and unframed text. |
| [Alignment](../../../../design/explorer-review/reference/light/09-bubble.jpg) | Incoming spans 358–504 at rows 710–750. Outgoing spans 890–1037 at 763–803. | Place a gray incoming message above a black outgoing message. Both have the same height. The opposite edges align with the message column. |
| [Reactions](../../../../design/explorer-review/reference/light/09-bubble.jpg) | Frame rows 912–1107. The outline spans 358–610 at 953–994. The thumbs-up extends to row 1010. The sparkle starts at row 1009. The second message ends near 1037,1066. | Place 👍 2 across the lower right edge of the first message. Place ✨ 1 across the upper left of the dark reply. Keep both counts unchanged on activation. |
| [Group](../../../../design/explorer-review/reference/light/09-bubble.jpg) | Incoming rows 1216–1256 and 1265–1305 start at 358. The first outgoing row spans 1326–1366 and ends at 1037. | The gap increases from 8 to 20 between pairs. The first image ends before the fourth message. Use the source for the final outgoing reply. |
| [Links and buttons](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg) | The visible guide spans 358–672 at rows 143–214. The report spans 358–686 at 227–268. | The top cuts off the heading. Put an underlined link below the guide sentence. Place Open report beside the next sentence. Only the guide requests a browser. |
| [Collapsible content](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg) | Frame rows 377–483. Closed message spans 358–851 at 394–466. | Center the paired vertical chevrons and Show more under the opening sentence. Expansion inserts two sentences and changes the label to Show less. |
| [Tooltip](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg) | Frame rows 575–681. Message and indicator span 795–1037 at 608–665. | White text on black aligns right. A circled check overlaps the lower right edge. Hover reveals the exact read time. |
| [Popover](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg) | Frame starts at row 773. Message and indicator span 358–618 at rows 806–863. | Red text on pale pink aligns left. The circled information icon sits at the lower right. Opening shows the failure title above the missing lockfile reason. |
| [Rich content](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg) | Tile spans 358–547 at rows 988–1047. The next message spans 358–901 at rows 1060–1146. | A gray square precedes the filename. Smaller muted metadata sits below the filename. The long gray message wraps to three lines at this width. |
| [Custom style](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg) | Outer message spans about 357–533 at 1272–1315. | Use a thin green border, pale green fill, small green text and smaller corner radii than the default messages. |

## Source dimensions and hidden states

The pinned [story source](../../research/01-source.md) limits each group to 42.5 root font sizes.
This source length uses the root font size as its unit. It equals 680 logical pixels at a 16-pixel root size.
The file preview uses the Kit size step 10. The metadata uses the extra-small text setting.
The component uses small text, horizontal padding step 3 and vertical padding step 2 for ordinary messages.
The images show closed examples. Check hover text, expanded content, link destinations and dismissal through the [interaction examples](gallery.feature).

## Reject these differences

1. Remove one heading or reorder one description. The heading comparison must fail.
2. Put both Alignment messages on the left. The opposite-edge check must fail.
3. Change the file preview into a rectangle. The square check must fail.
4. Stretch the 680-pixel column to the full 854-pixel frame. Reject the changed side margins.
5. Move either reaction into the text row. The edge check must fail.
6. Replace the file example with a plain filename. Reject the missing preview, metadata and wrapped paragraph.
