# Input visual checks

## Measured light captures

Each image measures 1141 × 1399 pixels. Coordinates start at the upper left and include both edges.
Use the linked image for each row. Numbers give heading top, outline range and field top in pixels.
A dash means the capture omits that part. Do not infer a location across scroll positions.
Use the [heading table and twelve exact label-value pairs](../../features/03-story.md#scenarios) for every row.

All three views keep Input at x271, y62 and its description at y100. Content starts below y135 and ends before y1370.
The first view shows Size: Medium above Default at the right, near y158.
Each section starts at x271. Medium dark headings precede smaller muted descriptions by about 23 pixels from top to top.
White rounded groups have thin pale outlines from x271 to x1124.
Standard fields occupy x442–953, centered with 170 pixels inside either edge.
Use 16 pixels inside the group vertically and between successive fields.
Fields measure 512 × 32 pixels. Use thin rounded gray outlines, white fill and vertically centered dark text.
Left-align values with a small inset. Use muted gray for empty prompts. Clip long values inside their slots.
Keep small trailing icons on the center line. Apply this pattern unless the row specifies a difference.

| Section in scroll order | Heading | Outline | Field tops | Content and exceptions |
| --- | --- | --- | --- | --- |
| [Default][one] | 192 | 239–352 | 256, 304 | “Hello 世界，this is GPUI component, this is a long text.” with Close at right. Empty email shows “Enter text here...” below. |
| [States][one] | 393 | 440–601 | 457, 505, 553 | Gray disabled “This is disabled input”, white “This is read-only input”, then masked “this-is-password-中文🚀🎉”. Eye precedes Close. Reveal changes Eye to EyeOff. |
| [Content type][one] | 642 | 689–1282 | 706 through 1234 every 48 | Twelve rows in table order. Labels start at x442. Fields occupy x646–953. Mask Password, New password and Credit card security code only. Each has a right toggle. |
| [Alignment][one] | 1323 | — | — | Description at 1346. Source places “Centered Text” and “Right Aligned Text” in equal flexible columns. Center the first value and end-align the second. Wrap on shortage. |
| [Prefix and suffix][two] | — | clipped–285 | 141, 189, 237 | Search then “Search some thing...”. Search then “This input have prefix and suffix.” then Info. “This input only support [a-zA-Z0-9] characters.” then Info. No Close while empty. |
| [Composed states][two] | 326 | 373–486 | 390, 438 | Search, jane.doe@example.com, Close, Info. Muted disabled row has Search, disabled.account@example.com and Info only. |
| [Currency][two] | 527 | 574–681 | 591 | Blank field. Center Value: "" at y646. Enter 12345.678 to see 12,345.678. |
| [Phone mask][two] | 722 | 769–902 | 786 | Empty guides follow (999)-999-9999. Stack Value: "" and Unmask Value: "" at y841 and 867. Left-align the pair within a centered column. |
| [Mask pattern][two] | 943 | 990–1123 | 1007 | Empty guides follow AAA-###-AAA. Same two empty reports at y1062 and 1088. ABC123XYZ displays ABC-123-XYZ. |
| [Validation][two] | 1164 | 1211–1276 | 1228 | One empty field shows “validate to limit float number.” Reject letters. No suffix icon. |
| [Clear on Escape][two] | 1317 | starts 1364 | — | Description at 1340. Source gives “Enter text and clear it by pressing ESC”. Show Close only with text. |
| [Focused value][three] | — | 147–206 | — | Center “Value: None” at y171 without a field border. Focused public text replaces None. |
| [Custom appearance][three] | 247 | 294–385 | 311 | Gray rectangular block spans x442–953 and y311–368. Monospaced “Custom Input use monospace, 0123456789.” at y334. Bottom rule only. |
| [Context menu][three] | 426 | 473–538 | 490 | “Input with custom context menu...” with no open popup. Open Custom Action, separator, Copy and Paste in order. |
| [Text color][three] | 579 | 626–691 | 643 | “Custom text color input” uses the blue information color. Keep the white field and standard border. |
| [Atomic inline tokens][three] | 732 | 779–977 | 796 | Editor spans x288–1107 and y796–827. Show “Ask @alice to review [Image 1] 🙂” with Alice and Image 1 chips. Follow the token layout below. |
| [List][three] | 1018 | 1080–1145 | 1097 | Description wraps to two lines. “Metric, such as cpu.load” starts empty. Place matches below the field. No initial menu. |
| [Completion][three] | 1186 | 1233–1329 | 1250 | “Type $ to complete a variable”. Align “Enter submits when no menu is open.” below at x442, y1297. No initial choices. |

[one]: ../../../../design/explorer-review/reference/light/36-input-visual-only.jpg
[two]: ../../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg
[three]: ../../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg

In the token editor, place SquareTerminal, Image, Sparkles and AtSign before the dark Send button at right.
The icon centers are near x933, 965, 997 and 1029 at y812. Send occupies x1049–1100 and y800–823.
Below, align Save draft and Restore draft at x288 and x380. Both buttons span y844–867.
Readonly and Disabled start unchecked. Their boxes center near x514 and x612 at y856.
Show Text, References and Tokens at y890, 917 and 943. Start labels at x288 and values at x388.
Show the original text, “person:alice 4..10, image:1 21..30”, then Alice and Image 1 in order.

## Source dimensions

The [story](../../research/01-source.md) uses w_128 except for full-width tokens.
Content labels use w_48 with gap_3. Alignment uses gap_4. Custom appearance uses px_6, py_3 and border_b_2.
The [section builder](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) uses gap_1 for captions, gap_4 for children and mb_6 after each group.
These names specify theme spacing. Only the measurements above describe captured pixels.

## Reject differences

Reject missing, extra, duplicated or reordered sections, values, actions and suggestions.
Reject shifted columns, stretched fields, unequal row gaps, overlapping controls, clipped icons or page-wide horizontal overflow.
Compare at the original size before checking narrow wrapping. Do not use a different scroll position to measure a missing row.

Inspect glyph shapes, exact colors, border thickness, corner rounding, font weight, text alignment, wrapping and clipping manually.
Inspect the separator, token chips, icon order and disabled tint manually.
The images omit Alignment fields, the Escape field, two headings, open menus and revealed text.
Check these against the source in the running gallery. No dark capture establishes pixel parity.

## Open menus and limits of the checks

The List search delay is 150 milliseconds. Omit an exact match and replace old results when the query changes.
Completion uses w_72, max_h_64 and vertical scrolling. Start with EDITOR selected.
Pair each variable with its muted explanation in order.

| Variable | Explanation |
| --- | --- |
| EDITOR | default editor |
| HOME | user home directory |
| LANG | locale identifier |
| PATH | executable search path |
| PWD | working directory |
| SHELL | login shell |
| TERM | terminal type |
| USER | current user name |

Check the menu width, scroll limit, explanations, token action glyphs and Search and Info slots visually.
Check the exact readout punctuation and displayed mask guides visually. A raw draft cannot prove the painted value.
Check the unlabeled extra controls, prompt placement, space around groups and each heading position against the image.
The accessibility check compares ordered heading pairs. It cannot exclude unrelated labels between pairs.

## Repeat the independent review

Use English, the light theme and Medium size in Local and signed Server modes.
Record each mode separately. Compare the whole 1141 × 1399 window at the original scale.

1. Open [view one][one] at the top. Measure the first horizontal outline at y239, then y440 and y689.
2. Check the first outer field corner at x442, y256. Check the disabled field at x442, y457.
3. Check Name at x646, y706. Reject a common shift even if the spacing stays correct.
4. Empty Default email, the alphanumeric suffix and Clear on Escape. Inspect each prompt in its own field.
5. Expect “Enter text here...”, “This input only support [a-zA-Z0-9] characters.” and “Enter text and clear it by pressing ESC”, respectively.
6. Focus each field. Confirm the prompt disappears after typing and returns when the field becomes empty.
7. Reveal only the States password. Check its value and EyeOff icon. Both Content type passwords must stay masked.
8. Hide it. Confirm the same field shows one bullet per character and Eye returns.
9. In [view three][three], place the caret immediately after Image 1. Press Backspace once.
10. Expect the caret between the remaining spaces and the report “person:alice 4..10”. Type x without moving focus.
11. Expect “Ask @alice to review x 🙂”. Restore the saved draft and confirm both tokens and their original ranges.
12. Select Image 1 with Shift+Left from its right edge. Press Delete, then Undo.
13. Expect the whole chip to return. Reject a partial label, duplicate token or change to Alice.
14. Open a fresh List and type cpu. Inspect the interval before matches arrive using a frame recording.
15. Keep the query and focus. Reject an empty result panel, skeleton rows and premature results.
16. Expect the three rows from the [gallery case](../../features/03-story.md#scenarios). Repeat with cpu.t before the first search finishes.
17. Expect only cpu.temperature. Reject a flash of the old three rows.

The [metric delegate](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L42-L60) waits 150 milliseconds.
It inherits [loading false](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/delegate.rs#L114-L117).
The [popup](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/list_popup.rs#L75-L82) requires loading or results.
The test clock checks the timing. The driver cannot observe the painted caret, prompt pixels, skeleton or empty popup surface.
The accessibility check requires the prompt on its own field. A painted prompt alone cannot satisfy it.
