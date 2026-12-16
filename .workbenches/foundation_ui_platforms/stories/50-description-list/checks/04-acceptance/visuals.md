# DescriptionList visual checks

## Measured light image

[Full Kit image](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) measures 1141 × 1399 pixels. Coordinates start at the upper left.
Ranges include both ends. Text ranges measure dark ink below gray level 170. They do not measure font size.
The navigation ends at x254. The detail area starts at x255. The list center is x698.
The default state is horizontal, bordered and Medium. Both menus are closed.

Apply these checks to every row below. The list spans x338–1057 and y216–597 with rounded corners.
White value cells meet pale label fills. Sample gray levels are 255 and 249 respectively.
Thin gray rules measure about 225. Compression changes individual samples.
Use small regular dark labels and larger regular black values. Align text left.
The first label starts near x347 and its value near x467. Rows touch at their rules.
Reject clipping, substituted text, icons, extra headings, missing entries, repeated items or reordered pairs.

| Section and local image | Position and appearance | Required content |
| --- | --- | --- |
| [Heading](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | Bold black title ink x272–434, y61–82. Gray regular copy x272–637, y100–114. White background and rule at y135. | DescriptionList above “Present labels and values in a structured summary.” |
| [Toolbar](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | Right aligned at x936–1108, y168–191. Two white buttons share a gray edge at x1040. Small regular black text. Rounded outer corners. | Size: Medium then Options. No arrow, zoom, reset or inline switches. |
| [Name](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | Top rule y216, bottom rule y251. A single pair fills the row. Both texts start at y228. | Name → GPUI Component |
| [Description](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | Rules y251 and y414. One full row. Value ink starts at y262, 300, 326, 364 and 391. | Description → the three paragraphs below. |
| [Version group](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | Rules y414 and y449. Three equal pairs start near x339, 578 and 818. Text starts at y425. | Version → 0.1.0, License → Apache-2.0, Author → Longbridge |
| [Separator](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | A pale full-width band fills y450–457 between rules y449 and y458. | Empty. Reject “--” and “File details”. |
| [Repository and Category](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | Rules y458 and y519. The first pair takes two thirds. Its underlined link starts at x467, y482. Category starts near x828, y470. Its value wraps at x947. | Repository → https://github.com/longbridge/gpui-kit and Category → “UI, Desktop,” above “Framework” |
| [Platform](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | Rules y519 and y597. Full width. Label lines start at y530, 553 and 576. The value starts at x468, y530. White space follows the list. | “This is a long” / “label for” / “Platform” → macOS, Windows, Linux |

### [Description text](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

UI components for building fantastic desktop application by using GPUI.

Contains a lot of useful UI components, such as **Button**, **Input**, **Table**, **List**, **Select**, **DatePicker** ...

You can easily create your native desktop application by using GPUI Component.

Only the six component names use bold text. The second paragraph wraps after “List,”.
The last wraps after “GPUI”. Reject raw Markdown marks or additional paragraphs.

## Source dimensions and actions

See the [Kit files](../../research/01-source.md). The story uses 4 spacing units of padding and 6 units between toolbar and list.
Center the list. Limit its width to 720 logical pixels. Keep three columns.
The horizontal label width is 120 logical pixels. The border is one logical pixel.
The separator uses two spacing units. Vertical places each label above its value within the same column group.
Move the label rule from the side to the bottom. Keep the row order and spans.

| Size menu order | Horizontal padding | Vertical padding | Gap without borders |
| --- | ---: | ---: | ---: |
| XSmall | 4 | 2 | 2 |
| Small | 4 | 2 | 2 |
| Medium | 8 | 4 | 4 |
| Large | 12 | 6 | 8 |

These values use logical pixels. Bordered removes row gaps. Clearing Bordered removes padding, outlines, label fills and rules.
Keep the empty separator. Check only the selected size. Options lists Vertical above Bordered.
Initially only Bordered has a check mark. Each toggle preserves the other setting.
Reject an off-center frame, unequal thirds, misplaced separator, wrong menu order or any text crossing the next cell.

## Measured label edges in the [light image](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

Measure the vertical rules between horizontal rules. Each range includes both end pixels.
The fill ends with the label. It can stop before the value ends.

| Label | Left rule x | Right rule x | Visible y |
| --- | --- | --- | --- |
| Name | Frame only | 458 | 217–247 |
| Description | Frame only | 458 | 252–282 |
| Version | Frame only | 458 | 415–445 |
| License | 578 | 697 | 415–445 |
| Author | 818 | 937 | 415–445 |
| Repository | Frame only | 458 | 472–502 |
| Category | 818 | 937 | 459–489 |
| Platform | Frame only | 458 | 520–596 |

At x458 the Description divider ends at y282. The space below stays white through y413.
Repository sits lower than Category. Its label starts 13 pixels below the start of the row.
The five inner horizontal rules span the list at y251, 414, 449, 458 and 519.
The outer frame supplies the last line at y597.

## Manual comparison

Repeat these steps in Local and signed Server modes. Save the mode, size, options and first difference with each capture.

1. Open DescriptionList in English with the light theme. Set the window to 1141 × 1399 pixels.
2. Compare the default view beside the linked image at actual size. Align the frame at x338 and y216.
3. Magnify all four corners. Match the rounded contour and gray border. Reject square corners and doubled lines.
4. Trace each divider against the table. Check white space below Description and both sides of License, Author and Category.
5. Compare the heading, copy and first label at actual size. Match letter shapes, relative weights and colors to the image.
6. Read all three paragraphs. Compare the six bold words and five text lines above. Reject clipped letters or extra icons.
7. Check the single continuous underline below the repository address. Check the two Category lines and three Platform lines.
8. Open Size. Check one mark beside Medium. Select Large and reopen Size. Only Large has a mark.
9. Restore Medium. Open Options. Check one mark beside Bordered. Enable Vertical and reopen Options. Both entries have marks.
10. Dismiss Options. Check one bottom rule below each pale label. Reject left and right label rules. Keep all five row rules.
11. Clear Bordered. Check white space under each label and across the empty separator. Reject residual tint, frame or rules.
12. Clear Vertical. Check the same unfilled labels beside their values. Enable Bordered and compare with the original image again.
13. With a screen reader, read from Name through Platform in each layout. Each label precedes its own value exactly once.
14. Verify that the separator announces no text. Reject extra headings, controls and decorative names.

The desktop checks inspect painted edges and fills. They also measure named content and menu state.
Manual review covers final color blending, corner contours, typography, line breaks, clipping, underline, unnamed artwork and spoken order.
Only the initial light state has an image. Use the [Kit source](../../research/01-source.md) for the other states.
