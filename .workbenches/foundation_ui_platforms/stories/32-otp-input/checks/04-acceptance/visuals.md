# OtpInput visual checks

Use the [original light Kit image][kit] at 1141 × 1399 pixels.
Measure from the top left. Each rectangle gives left, top, width and height in image pixels.
The anchors below estimate visible edges to one pixel. Text anchors use the first visible ink.
Compare the story within the content pane when the host frame differs.

## Measured image anchors

The white pane begins at x 255 below the top strip at y 34. Its bottom is y 1370.
The left navigation highlights OtpInput between NumberInput and Pagination.
The bold black OtpInput heading begins near (271,61). The gray description begins near (271,100).
It reads “Enter short verification and recovery codes with clear grouping and masking controls.”
A fine rule crosses the pane at y 135.
The [toolbar][kit] occupies (952,152,173,24), with 16 pixels to the right.
Read “Size: Medium” then “Options” in regular black text.
The two white buttons share a light outline, rounded outer corners and a divider at x 1056.
Neither closed button shows an icon.

Apply these checks to every section below.
Left-align the medium gray heading and smaller muted description at x 271.
Use the exact text below. Keep each on one line at this width.
Each white rounded panel has a thin pale gray outline and 16 pixels of clear space inside its border.
Panel edges leave 16 pixels on each side of the pane. Center each row at x 698.
Use rounded square white cells with fine light gray borders, except for the disabled fill.
Leave 4 pixels between adjacent cells and 20 across groups. Never draw separators.
Keep all cells visible on one line per row. Reject overlap, cropping, spill, duplicate rows and additional controls.

### [Default][kit]

Heading y 200. Description y 223 reads “Six cells with masking and value updates.”
Panel (271,247,854,66). Six empty 32-pixel squares start at y 264.
Their left edges are 584, 620, 656, 708, 744 and 780.
Reject a single group, placeholder marks, a counter or an initial report.
After completion, center “Value: 012345” below the row. Masking leaves this report readable.

### [Grouping][kit]

Heading y 361. Description y 384 reads “Cells can be shown as one or several groups.”
Panel (271,408,854,114). Both rows use 32-pixel squares and one centered dark Asterisk icon per cell.
The top row at y 425 starts at 592, 628, 664, 700, 736 and 772. Reveal 123456.
Leave 16 pixels between rows. The lower row at y 473 starts at 576, 612, 664, 700, 752 and 788.
Reveal 01, 23 and 45 in three pairs. Reject reversed rows, missing zeros or an extra gap above.

### [Custom size][kit]

Heading y 570. Description y 593 reads “Custom cell dimensions.”
Panel (271,617,854,89). Four 55-pixel squares start at y 634 and x 582, 641, 700 and 759.
Center one larger dark Asterisk in each. Reveal 6543 in one row.
Reject trailing cells for 21, a middle gap or a size change after selecting Large.

### [Disabled][kit]

Heading y 754. Description y 777 reads “Disabled input with a value.”
Panel (271,801,854,66). Repeat the Default horizontal positions at y 818.
Use six 32-pixel squares in two triples. Use pale gray fills and faint centered Asterisk icons.
Reveal 123456. Reject an active ring, an edit, dark marks or missing values.

## Source dimensions and states

Use the [story and component sources](../../research/01-source.md).
The story uses gap_5 between children. Each section adds mb_6 below its box.
The section heading uses medium weight. Its description uses text_xs and muted foreground.
The section hides horizontal overflow. Verify the row still fits at the capture width.
At a 16-pixel root, gap_1, gap_4 and gap_5 give 4, 16 and 20 pixels.
The size menu lists XSmall, Small, Medium and Large. Check marks only the selected item.
Their square sides are 24, 24, 32 and 44 logical pixels. Digit styles are text_xs, text_sm, text_sm and text_base.
Custom uses 55 logical pixels and half that size for digit text.
Cells use a one-pixel input border and the theme radius. Center each digit or Asterisk in both directions.
Asterisk uses secondary foreground. Disabled uses muted foreground and half opacity.
Options contains only Masked. Check starts beside Masked and disappears when cleared.
Apply Masked to all five rows. Never show both a digit and its mask.
Focus outlines the next empty cell. A full row keeps the outline on its last cell.
An empty active cell shows a blinking caret with a three-pixel stroke and h_4 height.

## Resize with a completed code

1. Clear Masked at Medium. Select Large. Verify 44-pixel standard cells and four 55-pixel custom cells.
2. Enter 012345 in Default. Check “Value: 012345” below the row.
3. Enable Masked. Select XSmall. Check 28 centered Asterisk icons and the unchanged report.
4. Reopen Size. Check that only XSmall has a check mark. Dismiss the menu.
5. Clear Masked. Read 012345, 123456, 012345, 6543 and 123456 from top to bottom.
6. Repeat steps 3 through 5 for Small and then Medium. Check only the current size.
7. Compare the revealed digits at XSmall and Small. Small uses larger text inside the same 24-pixel squares.
8. Reject any custom resize, lost zero, reset mask, shifted group boundary or changed report.

These row widths follow from cell sizes and gaps in the source. They exclude panel borders and padding.

| Size | Default and Disabled | One group | Three pairs | Custom |
| --- | ---: | ---: | ---: | ---: |
| XSmall and Small | 180 | 164 | 196 | 232 |
| Medium | 228 | 212 | 244 | 232 |
| Large | 300 | 284 | 316 | 232 |

Only the initial Medium image establishes the four panel tops at 247, 408, 617 and 801 pixels.
Completion adds the report below Default with a gap_4 space. Allow the sections below it to move down.

## Manual evidence still required

Inspect actual font weight and size, colors, corner radii, border strokes, opacity, caret blink, focus ring and painted icon shape.
Compare pane margins, toolbar alignment, text ink anchors, clipping and every unnamed or unexpected item against the image.
Check menu order, report placement, disabled event counts and accessibility state separately.
The light image shows closed menus and no active edit. No dark capture exists for this story.
Use source checks for other states. Record Local and signed Server results separately.

[kit]: ../../../../design/explorer-review/reference/light/50-otpinput.jpg
