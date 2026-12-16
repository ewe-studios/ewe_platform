# Tag visual comparison

Use the [original light Kit image](../../../../design/explorer-review/reference/light/76-tag.jpg) at 1141 × 1399 pixels.
Compare Local and signed Server independently. Use the same light theme, English labels and Medium selection.
The image shows one closed menu state. It supplies no dark theme or open menu reference.

## Screenshot measurements

Coordinates below are approximate image pixels from the upper left. Each rectangle gives left, top, width and height.
The sidebar ends near x 254. The content starts at x 271 and ends at x 1125.
The black bold Tag title starts near (271, 61). The gray description starts near (271, 100).
It reads “A short item that can be used to categorize or label content.”
A hairline separates the header at y 135.
The white Size: Medium button has a thin gray edge and rounded corners at (1020, 152, 105, 24).
Align its right edge with the frames. Leave about 16 pixels at each side of the content area.

Each gray heading aligns with the left frame edge. Each white frame has a thin light gray border and rounded corners.
Leave about 16 pixels above and below the tags inside each frame.
All tags have centered single-line text without icons, close buttons or selection marks.
Use an 8-pixel gap between adjacent tags. Keep every label visible without overlap or truncation.

| Section and Kit image | Heading top | Frame | Tag bounds and order |
| --- | ---: | --- | --- |
| [Default](../../../../design/explorer-review/reference/light/76-tag.jpg) | 192 | 271, 220, 854, 59 | One centered row at 454, 237, 487, 25. Tag, Secondary, Danger, Success, Warning, Info, Custom. |
| [Outline](../../../../design/explorer-review/reference/light/76-tag.jpg) | 319 | 271, 347, 854, 59 | One centered row at 454, 364, 487, 25. Tag, Secondary, Danger, Success, Warning, Info, Custom. |
| [Rounded](../../../../design/explorer-review/reference/light/76-tag.jpg) | 446 | 271, 474, 854, 59 | One centered row at 491, 491, 413, 25. Tag, Secondary, Danger, Success, Warning, Info. |
| [Square](../../../../design/explorer-review/reference/light/76-tag.jpg) | 573 | 271, 601, 854, 59 | One centered row at 491, 618, 413, 25. Tag, Secondary, Danger, Success, Warning, Info. |
| [Colors](../../../../design/explorer-review/reference/light/76-tag.jpg) | 700 | 271, 728, 854, 92 | First line at 378, 745, 634, 25. Neutral, Red, Orange, Amber, Yellow, Lime, Green, Emerald, Teal, Cyan. |
| [Colors continued](../../../../design/explorer-review/reference/light/76-tag.jpg) | Same heading | Same frame | Second line at 378, 778, 480, 25. Sky, Blue, Indigo, Violet, Purple, Fuchsia, Pink, Rose. |

## Kit source dimensions and styles

See the [source index](../../research/01-source.md) and [section and toolbar code](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs).
Kit uses medium weight for headings. Each frame centers its contents and hides horizontal overflow.
The story uses gap_3 between sections and each section uses mb_6 below it.
Only Colors wraps. Its inner block has a 640 logical pixel maximum width. Align both lines to its left.
Use gap_2 in both directions. At a 16 pixel root font these spacing steps equal 12, 24 and 8 pixels respectively.

Each tag has a one pixel border and line height 1.25 times its font size.
At the same root size, use these logical pixels before rounding.

| Menu selection | Font | Horizontal padding per side | Vertical padding per side | Height | Standard corner radius |
| --- | ---: | ---: | ---: | ---: | --- |
| XSmall and Small | 10 | 6 | 2 | 18.5 | Half theme radius |
| Medium | 12 | 10 | 4 | 25 | Theme radius |
| Large | 14 | 10 | 4 | 27.5 | Theme radius |

- Default uses near black, light gray, red, green, gold, cyan and indigo fills in order.
  Use light text except for dark Secondary text. Custom uses indigo 500 with indigo 50 text.
- Outline retains the same widths and standard radii. Use transparent fills and matching colored text and edges.
  Secondary uses muted text and the theme border. Custom uses indigo 500 for text and edge.
- Rounded uses the first six Default styles with fully rounded ends. Kit requests one root font unit for the radius.
- Square uses the first six Default styles with zero radius. Align each tag under its Rounded counterpart.
- Colors uses each named hue at shades 50, 200 and 600 for fill, border and text in light mode.
  Use standard radii. In dark mode use half opacity shades 950 and 800 for fill and border. Use shade 300 text.

## Rejection checks and evidence

Reject missing, duplicate, extra or reordered sections and tags. Reject Gray, stray Custom, symbols and extra actions.
Reject offset headings, uneven gaps, incorrect heights, changed column alignment, clipped text and a centered second color line.
Reject a solid Outline fill, swapped hues, square pills, rounded Square corners or an unscaled group.
Open Size and check only the current choice has a check mark. Change the size and check that the menu closes.
Reflow Colors when widths change. Do not require the Medium line break at other sizes.

The desktop checks read named text, button labels, named images and box coordinates.
Compare the following manually in both modes and save a capture for each comparison.

- Check frame edges, frame padding, page margins, title weight, heading weight, button edge and exact toolbar alignment.
- Check font face, text baseline, inner padding, foreground, fill, border thickness, hue, opacity and corner radii.
- Check menu marks, clipping, unnamed symbols, duplicate names hidden by the observation map and unnamed extra content.
- Check theme changes and language changes separately. Preserve the current selection and caller text.

## Compare each matching pair

1. Open Tag in Local mode. Select the default light theme and Medium.
2. Capture the full window at the reference size. Keep one image pixel per logical pixel for this comparison.
3. Zoom without smoothing. Count both end pixels when reading a range.
4. Check the Rounded frame from y 474 through 532. Check Square from y 601 through 659.
5. Use the table to locate each tag. Repeat the checks below for each applicable pair.
6. Repeat in signed Server mode. Save the mode, label, measured colors, corner result and capture for each pair.

The first two position columns give measured left edges in the [Kit capture](../../../../design/explorer-review/reference/light/76-tag.jpg).
The last column gives source colors from the [light theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json)
and [color table](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json).
Compression changes image samples. Use source values for the desktop edge checks.

| Label | Default and Outline x | Rounded and Square x | Edge and solid fill |
| --- | ---: | ---: | --- |
| Tag | 454 | 491 | #171717 |
| Secondary | 505 | 542 | #e5e5e5 |
| Danger | 596 | 633 | #ef4444 |
| Success | 668 | 705 | #22c55e |
| Warning | 746 | 783 | #eab308 |
| Info | 823 | 860 | #06b6d4 |
| Custom | 875 | Absent | #6366f1 |

- Check the left edge at y 249, 376, 503 and 630 respectively.
  Each edge must use the listed color. Follow the one pixel outline around all four sides.
  The desktop test allows ten levels per color channel for edge sampling and pair comparisons.
- Move six pixels right from each left edge at those heights. This avoids the text.
  Default, Rounded and Square must show the solid fill. Outline must show the white frame behind it.
  Reject any status fill inside Outline. A white background alone cannot distinguish opaque white from transparency.
  Inspect the style on a contrasting background to confirm that the background shows through.
- Check all four corners of Default and Outline. Each uses the same standard radius, six logical pixels in the base theme.
  Verify the Outline edge follows the same curve as Default. Reject a full pill or a right angle.
- At y 491 and 515, check both ends of each Rounded tag. The outer corner pixels show the frame.
  The curved ends meet the vertical midpoint at y 503. The visible end radius is half the 25 pixel height.
- At y 618 and 642, check both ends of each Square tag. The fill reaches all four right angles.
  Reject any cutaway corner, even when the width and label match Rounded.

The desktop observer samples the left edge. Its window sample grid uses whole percentages.
That grid cannot reliably isolate individual corner pixels or text-free padding on each tag.
Keep these manual checks open until captures and the transparency comparison are available.
