# Clipboard visual checks

## Reference and measurement

Use the [light Kit image](../../../../design/explorer-review/reference/light/15-clipboard.jpg) at 1141 × 1399 pixels.
Measure from the top left. Ranges include both ends. Text and icon ranges describe visible ink below 180 on a 0–255 grayscale.
Ink bounds do not give font sizes. Compression changes edge colors. White areas approach 255 and gray borders measure about 224–226.

## Source settings

- [Gallery](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L309-L338) uses four spacing units of header padding and one unit between lines. It hides horizontal overflow and scrolls the story vertically.
- [StorySection](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L384-L445) uses an outline, large theme radius and six spacing units below each section. It centers wrapping content and hides horizontal overflow.
- [ClipboardStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L57-L104) stacks two sections with three spacing units between them. Each inner row uses 480 logical pixels.
- [Clipboard](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/clipboard.rs) uses an extra-small ghost button. Only the active Copy icon changes to Check. It returns after two seconds.

## Page header

[Kit header](../../../../design/explorer-review/reference/light/15-clipboard.jpg) starts after the sidebar divider at x 254. Content starts at x 271 with 16 pixels of inset.
The white header holds two left-aligned lines without icons. The dark semibold double-extra-large “Clipboard” occupies x 272–375, y 61–82.
The muted regular “Copy text or generated values to the clipboard.” occupies x 272–609, y 99–114.
A one-pixel gray rule crosses the pane at y 135. Reject duplicate titles, clipped descriptions and sideways scrolling.

## Default

[Kit first section](../../../../design/explorer-review/reference/light/15-clipboard.jpg) starts with the medium-weight gray “Default” at x 272–322, y 155–167.
The extra-small muted “Copies a value supplied by the application.” occupies x 272–510, y 179–189.
Both lines align with the header. The rounded white frame has a one-pixel pale gray outline.
It spans x 271–1124, y 203–256 (854 × 54), with 16 pixels on each side.
Center one borderless button in this frame.
The dark overlapping sheets occupy x 658–669, y 224–235. Five blank columns separate them from the small dark “Copy value” at x 675–735, y 225–235.
Reject a reversed icon, extra field, colored button fill, missing label, off-center group, wrapped label or clipped icon.
Activation shows “Copied value: masked :false”. The check replaces the sheets without moving the label.

## With Input

[Kit second section](../../../../design/explorer-review/reference/light/15-clipboard.jpg) follows the first frame with 40 blank rows before the next heading ink.
The medium-weight gray “With Input” occupies x 272–344, y 297–311.
The extra-small muted “Copies the field's current value.” occupies x 272–449, y 320–330.
The rounded white frame repeats the pale one-pixel outline at x 271–1124, y 344–409 (854 × 66).
The gap between frames is 87 pixels. Center one white rounded field with a thin gray border at x 458–937, y 361–392.
Its 480 × 32 pixels leave 187 pixels per side and 17 above and below, including the frame edges.
The regular dark “https://github.com” occupies x 470–586, y 371–384.
The dark Copy sheets occupy x 911–922, y 371–382. The icon center sits 21 pixels from the right edge.
Keep the accessible name “Copy” without a visible suffix label. Reject an external copy button, narrow field, overlap, extra reset or persistent status.
Keep edits on one line and keep the suffix visible. Feedback reads “Copied value: ” followed by the exact current text.
Reject missing or extra sections below this frame. The capture shows empty white space there.

## Evidence limits

The desktop checks measure control bounds and read icon sources. The paint check reads field fill, border color, edge widths and corner radii. Inspect final visible pixels separately.
Check the header rule, long-text clipping, exact item count, label stability and notification placement visually.
The light image shows the initial state only. No local image establishes dark colors, focus, hover, notification or Check appearance.
Count visible notifications separately from callback invocations. The desktop exposes no writer or callback history.

## Resting input paint

[Input source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/input.rs#L946-L952) applies a solid background, theme radius and one logical pixel of border.
The [default theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/mod.rs#L807-L813) sets the input radius to six logical pixels.
The eight-pixel large radius applies to the surrounding frames.
The paint test accepts neutral outline channels from 224 through 231 on a 255-point scale.
This tolerance covers the compressed image samples and the light theme. It does not specify a new theme color.

1. Open Clipboard in Default Light in each mode. Leave the input unfocused and move the pointer outside both frames.
2. Compare the [Kit image](../../../../design/explorer-review/reference/light/15-clipboard.jpg) at original size. Use the field origin if the window differs.
3. Inspect row 376. Columns 458 and 937 measure 225 and 224 in grayscale. Column 800 measures 255.
4. Inspect column 800. Rows 361 and 392 measure 224 and 225. Adjacent interior pixels should look white.
5. Zoom without smoothing. At row 361, the upper left corner starts near white at column 458.
6. Follow the curve to column 464, where the top outline measures 224. Check the mirrored curve at each other corner.
7. Reject square fill behind rounded edges, gaps, double borders, colored tint or clipping from another layer.

## Confirmation transition

Use fresh views for each action in both modes. The resting capture cannot establish notification position or lifetime.

1. Record the resting button label and suffix positions. Confirm that both show Copy and no notification appears.
2. Press Enter on Copy value. Verify one “Copied value: masked :false” notification and a leading Check.
3. Compare the label position with the resting frame. Reject movement, overlap or a changed suffix.
4. In a fresh view, replace the address with “Résumé 42”. Click the suffix.
5. Verify one “Copied value: Résumé 42” notification. Only the suffix changes to Check.
6. Immediately edit to “Revised” and click the suffix again. Reject another notification. Paste into a separate field and verify “Résumé 42”.
7. Review the recording at two seconds. Copy returns in the same location. The simulated clock checks the exact boundary.
8. Click again. Verify “Copied value: Revised” and a new Check. Record any notification that hides the field or label.
