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
