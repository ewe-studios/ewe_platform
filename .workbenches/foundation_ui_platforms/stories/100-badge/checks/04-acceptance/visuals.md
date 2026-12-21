# Badge visual acceptance

[Original light image](../../../../design/explorer-review/reference/light/07-badge.jpg) · [Examples](../../features/03-story.md#scenarios) · [Kit source](../../research/01-source.md)

The image measures 1141 by 1399 pixels. Measure from the upper left. Horizontal coordinates increase rightward.
The table uses image pixels. Box edges follow the thin gray rules. Text ranges describe visible ink.
The left navigation ends at horizontal coordinate 254. All six example boxes span coordinates 271 through 1124.
The box centers share horizontal coordinate 698. Keep the example group centered when the page width changes.
Leave 68 pixels between adjacent box edges at this scale. Align all six headings at horizontal coordinate 272.
The bold Badge title occupies vertical coordinates 61 through 83. The lighter description occupies 99 through 114.
Compare the words with the [gallery examples](../../features/03-story.md#scenarios). The right-aligned Size control reads “Size: Medium” at 158 through 168.
Use regular dark headings, white boxes with rounded corners, small white count text, and circular portraits.

| Section and source | Heading and box vertical ranges | Visible contents at Medium |
| --- | --- | --- |
| [Icon](../../../../design/explorer-review/reference/light/07-badge.jpg) | 192–203, 220–269 | Bell then Inbox. Ink spans about 675–692 and 706–730 horizontally. Red 3 and red 99+ overlap their upper right corners. |
| [Count](../../../../design/explorer-review/reference/light/07-badge.jpg) | 310–321, 338–419 | Portraits 5518 and 28998859 center near 666 and 730. Keep red 3 and 99+ above the right edges. |
| [Badge icon](../../../../design/explorer-review/reference/light/07-badge.jpg) | 459–474, 488–569 | Portraits 5518 and 20092316 center near 666 and 730. Place the cyan check and yellow star at bottom right. |
| [Dot](../../../../design/explorer-review/reference/light/07-badge.jpg) | 610–621, 638–719 | Center portrait 5518 at 698. The red upper right dot has no digit. |
| [Color](../../../../design/explorer-review/reference/light/07-badge.jpg) | 760–771, 788–869 | Repeat portrait 5518 at centers 666 and 730. A blue 3 and green dot occupy the upper right corners. |
| [Nested](../../../../design/explorer-review/reference/light/07-badge.jpg) | 910–921, 938–1051 | Align portrait centers near 598, 678, 758 and 810 on a common horizontal line at 995. Use the pairs below. |

## Nested pairs

| Portrait | Upper right | Lower right | Portrait diameter at Medium |
| --- | --- | --- | --- |
| 5518 | Red 99+ for 212 | Cyan check | 48 |
| 20092316 | Green 2 | Yellow star | 80 |
| 22312482 | Green 3 | Green asterisk | 48 |
| 150917089 | Red dot | Red sun | 24 |

## Source measurements

The next table uses Kit logical pixels at the default text scale. These values come from Avatar, Icon and Badge.
The gallery keeps 16 logical pixels between adjacent portraits. The second and fourth Nested portraits retain their sizes.
The first two outer counts keep the Large offset. Count text stays at 10 logical pixels.
Anchor each dot at the upper end corner. Anchor each symbol at the lower end corner with a one-pixel border.

| Size | Bell and Inbox side | Adjustable portrait diameter | Symbol circle diameter | Dot diameter | Count top relative to host |
| --- | --- | --- | --- | --- | --- |
| XSmall | 12 | 16 | 10 | 6 | −4 |
| Small | 14 | 24 | 10 | 6 | −4 |
| Medium | 16 | 48 | 16 | 6 | −3 |
| Large | 24 | 80 | 24 | 6 | 2 |

## Reject incorrect results

1. Reject a missing, duplicate or reordered section, even if the page contains every expected word.
2. Reject a left-aligned group, swapped portrait, initials, blank image, missing glyph or detached marker.
3. Reject a resized fixed portrait, wrong corner, numeric dot or count that covers its neighbor.
4. Reject an Inbox command, Document pin, Clear button, Reset button or permanently visible size choices in the detail.
5. Check each size in both delivery modes. Inspect the actual artwork as well as the measured bounds.
6. Record the host, mode, viewport, selected size and actual capture separately. Keep the original Kit image unchanged.

The supplied image covers the light theme at Medium. Use Kit source for other sizes. Do not claim a dark image comparison.

## Light indicator paint

Use the Kit component theme files `default-theme.json` and `default-colors.json`.
The default light theme selects shade 600. Compare the paint before screenshot compression.

| Color | Expected background | Indicators |
| --- | --- | --- |
| Red | `#dc2626` | Both Icon counts, both Count markers, Dot, nested 99+, sun and final dot |
| Cyan | `#0891b2` | Both checks |
| Yellow | `#ca8a04` | Both stars |
| Blue | `#2563eb` | Color count |
| Green | `#16a34a` | Color dot, nested 2, nested 3 and asterisk |

Inspect all 17 backgrounds at XSmall, Small, Medium and Large.
A matching rectangle behind the visible marker does not count.
Reject a clipped marker or a foreground surface with different bounds or paint.
Confirm the actual portrait and glyph pixels in the live window separately.
