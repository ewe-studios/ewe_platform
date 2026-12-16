# Form visual comparison

Use the original Kit [light][L] and [dark][D] captures. Each image measures 1141 × 1399 pixels.
Measure from the top left. Each box below gives approximate left, top, width and height in screenshot pixels.
Text anchors use visible ink. Compare relative positions when the window changes.
The left rail ends at x 254. The detail extends to x 1140. The body has 32 pixels of space on each side.

## Measured appearance

The light canvas and field interiors are white. The dark canvas is near black with lighter inputs.
At (600, 310), the light and dark Email interiors read #FFFFFF and #161616.
At (600, 308), their thin borders read #E2E2E2 and #2B2B2B.
These compressed image samples describe appearance. They do not define theme values.
Use dark text on light and pale text on dark. Use muted gray for hints, placeholders and carets.
All fields use regular sans serif text, small labels, thin rounded outlines and vertically centered single lines.
Keep every row inside the body. No clipped text, overlap, horizontal scroll, floating controls or extra headings appear.

| Order and local images | Position, content and checks |
| --- | --- |
| 1. Heading [light][L] [dark][D] | Bold **Form** starts at (271, 61). The smaller gray “Form to collect multiple inputs.” starts at (271, 100). A thin divider crosses the detail at y 135. Reject a second heading or icon. |
| 2. Toolbar [light][L] [dark][D] | Two adjoining outlined buttons occupy (936, 168, 173, 24). “Size: Medium” takes about three fifths. “Options” ends at x 1109. Center the small text. No open menu or arrows appear. A rule runs from x 287 to 1109 at y 203. |
| 3. Name [light][L] [dark][D] | “Name” starts at (287, 223). One frame occupies (287, 241, 822, 32). “Mr.” starts at x 299. A down chevron centers at (369, 257). “Jason Lee” starts at x 384. Reject a second border or a detached prefix. |
| 4. Email [light][L] [dark][D] | “Email” starts at (287, 290). One small red asterisk follows at x 327. The empty frame occupies (287, 308, 822, 32). Muted “Enter text here...” starts at x 298. No error icon or message appears. |
| 5. Bio [light][L] [dark][D] | “Bio” starts at (287, 357). The frame occupies (287, 375, 822, 118). “Hello 世界，this is GPUI component.” starts at (298, 388). Retain blank space below. Small gray “Use at most 100 words to describe yourself.” starts at (287, 500). No counter or icon appears. |
| 6. Full width [light][L] [dark][D] | “This is a full width form field.” starts at (287, 529), about 19 pixels below the hint ink. Use plain body text slightly larger than the labels. No indent, frame, icon or label appears. The row spans the grid. The text occupies only its start. |
| 7. Birthday [light][L] [dark][D] | “Please select your birthday” starts at (287, 565). The frame occupies (287, 583, 822, 32). Muted “Select date” starts at x 298. A small outline calendar centers at (1092, 599). Gray “Select your birthday, we will send you a gift.” starts at (287, 622). Reject a saved date or open calendar. |
| 8. Newsletter [light][L] [dark][D] | The gray capsule occupies (287, 646, 36, 20). Its round thumb rests on the left. “Subscribe our newsletter” starts at x 331 with an eight-pixel gap. Center both on y 656. No field frame or check mark appears. |
| 9. Theme color [light][L] [dark][D] | “Theme color” starts at (287, 683). The frame occupies (287, 701, 822, 32). A bordered indigo square occupies (298, 709, 16, 16). “#6366F1” starts at x 322. A down chevron centers at (1090, 717). Reject a trailing swatch, missing digits or open palette. |
| 10. Future events [light][L] [dark][D] | An empty rounded outline square occupies (287, 746, 16, 16). “Use this color for future events” starts at x 311. Center both on y 754. Leave the rest blank to the footer at y 1370. Reject a switch, extra action or submit row. |

## Source rules for interaction

The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs) sets four spacing units of padding and three between groups.
It reserves 90 logical pixels for the prefix. Bio grows from five to twenty lines.
Horizontal labels reserve 140 logical pixels in one column and 100 in two.
The [grid](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/form/form.rs) uses eight logical pixels between Medium rows and 24 between columns.
Medium horizontal labels have a four-pixel gap. Vertical labels have a two-pixel gap.
Name and Email share the first row in two columns. Bio starts the next row.
The plain line spans both columns. Birthday follows. Newsletter starts in column one. Theme color follows it.
Horizontal two-column mode removes the empty label indent for both linked controls.
Reject a half-width line, shifted labels, reordered fields, lost drafts or a third column.
The captures show only the initial state. Check other states by interaction.

## Manual evidence still required

Inspect actual glyph contours, stroke weight, red marker color, font metrics, contrast and border radii in both themes.
Check the swatch fill against its code, separator lengths, prefix frame continuity, thumb position and square outline.
Check clipping, scrolling, text wrapping, Bio growth limits, focus order, label announcements and popup placement.
Check for extra unnamed content and controls outside the measured groups.
Desktop observations expose named rectangles, text and checked states. They cannot prove these paint and keyboard details.

[L]: ../../../../design/explorer-review/reference/light/30-form.jpg
[D]: ../../../../design/explorer-review/reference/dark/30-form.jpg
