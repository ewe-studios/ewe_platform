# ColorPicker visual comparison

Use the [Kit light capture](../../../../design/explorer-review/reference/light/17-colorpicker.jpg) at 1141 × 1399 pixels.
Measure from the top left. Each rectangle gives the left edge, top edge, width and height in image pixels.
Image positions are approximate. Rounded corners and compression affect the visible edges.
[Kit source](../../research/01-source.md) defines layout in logical pixels. Spacing conversions below use the default 16-pixel text scale.
Use the capture for the closed Medium state only. No dark or open capture exists for this story.

## Page and toolbar

[Kit header and toolbar](../../../../design/explorer-review/reference/light/17-colorpicker.jpg)

**Image.** The sidebar ends near x 254. The white header spans x 255 to 1140, from y 34 to 135.
The title starts near (271, 60). The description starts near (271, 100).
The single outlined “Size: Medium” button occupies about (1020, 152, 105, 24).
Its right edge aligns with both section frames. The page below the second frame stays empty until the status bar near y 1370.

**Source.** Use 16 pixels of header padding, a 4-pixel gap and a one-pixel bottom border.
Set “ColorPicker” in semibold 24-pixel type above muted “Choose and preview a color value.”
Use a small rounded outline button with no leading icon. Align the toolbar to the right.
Offer XSmall, Small, Medium and Large in order. Mark only the active size.
Stack the toolbar and sections with 24-pixel gaps. Each section adds 24 pixels below it.
Keep the header fixed. Scroll the story vertically. Hide horizontal overflow.
Reject an extra toolbar, reversed sections, a left-aligned button, cropped descriptions or a horizontal scrollbar.

## Theme Color

[Kit upper section](../../../../design/explorer-review/reference/light/17-colorpicker.jpg)

**Image.** “Theme Color” starts near (271, 204). Its description starts near (271, 227).
The outer frame occupies (271, 251, 854, 277), including rows 251 through 527. The inner card occupies (478, 268, 440, 243).
Both side margins inside the frame measure about 207 pixels.
“Accent color” starts near (495, 292). The help line starts near (495, 321).
The square at (869, 295, 32, 32) aligns with the right edge of the result at (495, 354, 406, 140).
The indigo paint spans approximately (496, 355, 404, 96).
On row 355, the indigo pixels span x 502 through 894. On row 362, they span x 496 through 899.
These measurements count pixels where the blue channel exceeds the red channel by more than 70.
Use the narrowing at both ends to check the curve. Compression can shift the first colored pixel.
The gray footer starts near y 451. Its label starts near x 508. Its value ends near x 888.

**Source.** Put “Select a color and preview the resulting value.” below the medium-weight title.
Both sections use a 4-pixel title gap, muted 12-pixel descriptions and centered content inside rounded outlines.
Use the light theme white background, neutral-200 borders, neutral-950 text and neutral-500 muted text.
Give the 440-pixel card a one-pixel border, large corner radius and 16-pixel padding.
Place medium-weight “Accent color” above muted 14-pixel “Used for primary actions and highlights.” with a 4-pixel gap.
Center the trigger vertically beside both lines. Leave at least 16 pixels between the text and the square.
Use indigo-500 (#6366F1) with a darker outline. Show no caret or text inside the square.
Leave 16 pixels before the rounded result. Clip the 96-pixel sample to its top corners.
Give the result a one-pixel border and hide overflow. Use a neutral-100 footer with 12-pixel horizontal and 8-pixel vertical padding.
Place muted 14-pixel “Selected color” on the left. Align medium-weight monospace “#6366F1” on the right.
Reject a stretched card, inset sample stripes, an extra icon, overlapping text or a value that differs from the paint.
Hover changes only the popup preview. Escape closes it. Selecting red-500 changes the square, sample and value to #EF4444.

## Color Select

[Kit lower section](../../../../design/explorer-review/reference/light/17-colorpicker.jpg)

**Image.** “Color Select” starts near (271, 580). Its description starts near (271, 603).
The frame occupies (271, 627, 854, 110), including rows 627 through 736. The fields occupy (478, 644, 440, 32) and (478, 688, 440, 32).
Both align with the card above. Their centers lie near y 660 and 704.
The swatches start near x 489, the labels near x 513 and the caret centers near x 899.

**Source.** Show “A framed field for forms: the whole field opens the picker, like a Select.”
Use the same heading and description styles as Theme Color.
Center two white rounded fields in one 440-pixel column. Leave 12 pixels between them.
Use one-pixel input borders. Center each row vertically. Separate the swatch, flexible single-line label and caret by 8 pixels.
Show a 16-pixel indigo square beside “#6366F1”. Below it, show an unfilled outlined square beside muted “Pick a color”.
End each row with a muted ChevronDown. Keep the caret visible when the label overflows. Clip the label without wrapping it.
Focus or opening highlights the border and shows a focus ring. Clicking anywhere in either field opens its own picker.
Reject missing, reversed or additional fields, duplicate arrows, a clear icon, a filled blank swatch or unequal widths.

| Size | Accent side | Field height | Field swatch side |
| --- | ---: | ---: | ---: |
| XSmall | 16 | 20 | 12 |
| Small | 20 | 24 | 14 |
| Medium | 32 | 32 | 16 |
| Large | 44 | 44 | 20 |

## Popup dimensions from source

[Closed triggers in Kit](../../../../design/explorer-review/reference/light/17-colorpicker.jpg) · [Popup source](../../research/01-source.md)

Use a 288-pixel popup. Place equal Palette and hue, saturation, lightness and alpha (HSLA) tabs in that order.
Palette starts active. Show twelve featured squares in pairs for red, blue, green, yellow, cyan and magenta.
Wrap the last square. Keep every square at 20 × 20 with a one-pixel darker outline and 4-pixel gaps.
Below a separator show stone, red, orange, yellow, green, cyan, blue, purple and pink in order.
Each row contains eleven shades from 950 down to 50. Reject compressed squares, missing shades and additional rows.
Show a 20-pixel preview beside the hexadecimal input only when a preview exists.
The HSLA tab replaces the palette with Hue, Saturation, Lightness and Alpha sliders in order.

## Check the preview corners and accent alignment

[Kit upper section](../../../../design/explorer-review/reference/light/17-colorpicker.jpg) · [Source dimensions](../../research/01-source.md#source-details)

The default large radius is 8 logical pixels. The result uses this radius on all four corners.
The sample uses it only on the top left and top right. Its lower corners are square.
The clip rectangle starts one pixel inside each edge of the result.
The driver reads the paint instructions. Inspect the final pixels for color outside the curves or a second layer behind them.

1. Open ColorPicker at 1141 × 1399 in the light theme. Keep Medium selected.
2. Magnify the sample without smoothing. Compare the two top corners with the rows measured above.
3. Trace the one-pixel outline through both turns. Reject any square color patch across the outline or outside it.
4. Follow the bottom of the fill at y 450. Expect a straight edge above the gray footer at y 451.
5. Select red-500. Verify that the picker closes. Check both curves again. Reject residual indigo or gaps at the footer.
6. Choose Large, Small, XSmall and Medium. Use the size table to check the square side at each step.
7. Measure from the top of the label box to the bottom of the help box. Include the 4-pixel gap.
8. Compare that midpoint with the square center. Allow half a logical pixel for rounding. Medium centers near y 311.
9. Check that the right edge stays flush with the result. Reject alignment with either text line alone.
10. Repeat in both delivery modes. Record each size and save a close view of any mismatch.

## Remaining visual checks

Compare the actual capture for exact typeface, weight, glyph size, text color, caret tint, radii and border shade.
Check the focus ring, hover and pressed outlines, title spacing, fixed header, toolbar alignment and empty space below the fields.
Check overflow at narrow widths and count all visible elements, including unnamed duplicates.
Inspect popup placement, separator appearance and slider tracks directly. The image cannot establish these states.
The desktop checks measure named elements and painted rectangles. They cannot count internal change events.
