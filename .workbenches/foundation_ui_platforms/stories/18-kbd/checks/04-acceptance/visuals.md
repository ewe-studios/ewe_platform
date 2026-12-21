# Kbd visual comparison

## Measured Kit pixels

Use the original [light Mac capture](../../../../design/explorer-review/reference/light/38-kbd.jpg) at 1141 × 1399 pixels.
Measure from the top left. Coordinates include both endpoints. Text ranges describe visible ink.
Compression can change an edge by one pixel.

The rail ends at x 254. The white page starts at x 255.
The bold dark title `Kbd` starts at x 271 and spans y 61–78.
The muted description reads “A tag style to display keyboard shortcuts” at y 99–114.
A horizontal line crosses the page at y 135.

Each heading, description and frame starts at x 271. Each rounded frame ends at x 1124.
The frames measure 854 pixels across with 16 pixels on each side.
The three rows share a center near x 698. Each frame leaves 16 clear pixels inside both horizontal borders.
The frames have 49 clear pixels between them, including the next heading and description.
All hints use centered gray text. Adjacent hints have eight clear pixels between them.
Each row fits on one line. Reject clipping, overlap, extra rows, missing hints and extra hints.

### 1. [Default](../../../../design/explorer-review/reference/light/38-kbd.jpg)

The heading spans y 155–167. “Displays single keys and multi-key shortcuts.” spans y 178–189.
The frame spans y 203–252. The eight muted, borderless hints span y 220–235.
Read left to right. Each symbol belongs to the text.

| Text | Horizontal pixels | Width |
| --- | --- | --- |
| ⇧⌘P | 564–602 | 39 |
| ⌃⌘T | 611–648 | 38 |
| ⌘- | 657–681 | 25 |
| ⌘+ | 690–716 | 27 |
| ⎋ | 725–744 | 20 |
| ⌫ | 753–773 | 21 |
| / | 782–801 | 20 |
| ⏎ | 810–830 | 21 |

Reject reversed punctuation, missing modifiers, borders or a separate icon.

### 2. [Outlined](../../../../design/explorer-review/reference/light/38-kbd.jpg)

The heading spans y 304–316. “An outlined treatment adds emphasis on dense surfaces.” spans y 327–338.
The frame spans y 352–403. Three white hints have a thin gray border and span y 369–386.
Read ⇧⌘P at x 638–678, ⌃⌘T at 687–726 and ⏎ at 735–757.
Their widths are 41, 40 and 23 pixels. Each adds two pixels to both dimensions of its Default hint.
Reject missing edges, shifted symbols, duplicate hints or a separate icon.

### 3. [Label](../../../../design/explorer-review/reference/light/38-kbd.jpg)

The heading spans y 455–467. The description spans y 478–489.
It reads “Shows text that is not a single keystroke, such as a range or a choice of keys.”
The frame spans y 503–554.
Read Esc at x 602–630, ⌘1–9 at 639–678 and ↑↓ at 687–713.
These muted, borderless hints span y 521–536. Their widths are 29, 40 and 27 pixels.
The white outlined Enter / Tab spans x 722–792 and y 520–537. It measures 71 × 18 pixels.
Reject a hyphen in the range, separate arrow icons, split choices or any other outline.

## Kit source dimensions and states

[Story layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L44-L99)
sets a 560-pixel inner width, a vertical gap of `gap_6` and centered wrapping rows with `gap_2`.
[Section rendering](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L431)
adds a bottom margin of `mb_6`. It centers the inner content and hides horizontal overflow.
Use medium headings, `gap_1` and extra-small muted descriptions.
The inner width and the measured outer frame width refer to different boxes.
At narrower widths, keep whole hints together and center each wrapped line in reading order.

[Hint styling](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/kbd.rs#L286-L305)
uses extra-small text, unit line height, half the theme radius and no shrink.
Use `min_w_5`, `px_1` and `py_0p5` for minimum width and horizontal and vertical padding.
An outline adds one pixel per side.
[Light colors](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/shell/src/default-tokens.json)
use #737373 text, #f5f5f5 plain fill, #ffffff outlined fill and #e5e5e5 borders.
The measured plain edge at (565, 228) is #f3f3f3. The outlined edge at (638, 378) is #e0e0e0.
All three sections show static text. Reject buttons, size selectors, a toolbar, selection marks and command effects.

## Verification limits

The desktop checks read named text, roles, bounds and light left edges.
They check Mac hint dimensions and gaps at default scale. At the reference width they also check row sizes and offsets.
Compare the full capture separately for page margins, frame size, padding, corner radii, all border sides, interior colors and font weight.
Check exact ink placement, unnamed icons, unnamed controls, clipping and wrapping at a narrow width separately.
The observer cannot count silent commands. Verify zero commands with an action trace.
No dark Kbd capture exists. Dark fill and border both use #262626. Inspect the dark interior and perimeter separately.

## Check each painted key

Measure the original light image at one image pixel per coordinate.
The table gives the smallest rectangle around pixels with grayscale values below 200.
These are visible strokes inside the key bounds above. They exclude the fill and border.

| Group | Text | Ink x | Ink y |
| --- | --- | --- | --- |
| Default | ⇧⌘P | 569–597 | 224–232 |
| Default | ⌃⌘T | 617–643 | 224–232 |
| Default | ⌘- | 662–676 | 224–232 |
| Default | ⌘+ | 695–711 | 224–232 |
| Default | ⎋ | 730–739 | 223–233 |
| Default | ⌫ | 758–768 | 224–232 |
| Default | / | 790–793 | 224–234 |
| Default | ⏎ | 815–825 | 224–232 |
| Outlined | ⇧⌘P | 644–672 | 374–382 |
| Outlined | ⌃⌘T | 694–720 | 374–382 |
| Outlined | ⏎ | 742–751 | 374–382 |
| Label | Esc | 607–625 | 525–533 |
| Label | ⌘1–9 | 644–673 | 525–533 |
| Label | ↑↓ | 692–708 | 525–533 |
| Label | Enter / Tab | 728–786 | 524–535 |

### Mac procedure for Local and signed Server

1. Open Kbd in English with the light theme and default text size.
2. Set the window to 1141 × 1399 at single pixel scale. Scroll to the top.
3. Capture the entire window without a shadow. Keep the title bar. Do not resize the file.
4. Save one lossless capture per mode inside the assigned worktree. Record the revision and mode.
5. Run the [capture check](check.md#painted-symbols) on each file.
6. Magnify each capture and the Kit image eight times without smoothing.
7. Compare each key rectangle with its ink rectangle. Check every letter, symbol, arrowhead and slash.
8. Reject cropped strokes, missing tails, joined symbols, edge contact or paint outside the key.
9. Check the two Command symbols separately at x 662–670 and 695–703, y 224–232. Each has four loops.
10. Check the minus at x 673–676 on y 229. Reject a vertical stem.
11. Check the plus across x 706–711 on y 229 and down x 708–709 from y 226–231.
12. Reject a missing arm or a sign that touches Command. Keep two clear columns between each modifier and sign.
13. Inspect all frame edges and the four outlined keys. Check the white interiors, rounded corners and centered text.
14. Narrow the window until a row wraps. Verify whole keys in reading order without clipped text.
15. Switch to dark appearance. Compare the #0a0a0a outlined interiors with the #262626 fill and perimeter.
16. Record the capture, affected key and failed stroke for each difference. Mark unavailable measurements as pending.

The desktop observer reports key bounds. Its percentage samples cannot resolve the four-pixel minus.
The separate capture check compares ink at fixed coordinates. It cannot establish font identity or detect every small cut.
If the window scale differs, record the scale and compare key-relative margins manually. Leave the fixed-size check pending.
For command verification, start an action trace after navigation. Read the page and inspect each hint without pressing a shortcut.
Expect zero Kbd commands. Record the trace separately. Leave this check pending if tracing is unavailable.
