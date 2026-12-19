# Textarea visual checks

Use the two original light Kit captures. Each measures 1141 × 1399 pixels.
Measure from the top left. The coordinates below are approximate screenshot pixels.
Read each rectangle as left, top, width, height. Measure headings at the top of their visible letters.
The second capture scrolls the content up 788 pixels. Count the repeated sections once.

## Shared appearance

The sidebar ends at x 254. The white content area starts at x 255.
The bold black Textarea title starts near (271,61). The muted description starts near (271,100) and reads “Input with multi-line mode.”
The header rule sits at y 135. The bottom bar starts at y 1370.
The outlined Size: Medium button sits at (1020,152,105,24) in the first capture.

Apply these checks to every row below. The left aligned gray headings start at x 271.
They use regular sans serif type near 16 pixels. Descriptions use smaller gray type near 12 pixels.
The white cards leave 16 pixels on each side. Both cards and fields have thin light gray rounded borders.
Each centered field leaves 147 pixels on each side of its card, except the wide token group.
Text starts about 11 pixels inside the field. Use regular dark sans serif type near 14 pixels with 20 pixel line spacing.
Empty prompts use gray. No field has a focus ring in these captures.
Reject extra icons, controls, headings, rows or borders. Reject missing items, reordered sections, displaced edges and incorrect sizes.
Compare each card with its own heading and field. Do not stretch short fields to fill their cards.

## Measured section anchors

| Order and Kit image | Heading top | Card | Field or group |
| --- | ---: | --- | --- |
| 1 [Textarea][first] | 192 | 271,220,854,388 | 418,237,560,320 |
| 2 [No Wrap][first] | 648 | 271,676,854,234 | 418,693,560,200 |
| 3 [Auto Grow][first] | 950 | 271,978,854,152 | 418,995,560,118 |
| 3 [Auto Grow][second] | 162 | 271,190,854,152 | 418,207,560,118 |
| 4 [Spell Check][first] | 1170 | 271,1198,854,92 | 418,1215,560,58 |
| 4 [Spell Check][second] | 382 | 271,410,854,92 | 418,427,560,58 |
| 5 [Auto Grow with No Wrap][second] | 542 | 271,570,854,72 | 418,587,560,38 |
| 6 [Submit on Enter (Chat)][second] | 682 | 271,710,854,80 | 418,735,560,38 |
| 7 [Paste Images (Composer)][second] | 830 | 271,877,854,72 | 418,894,560,38 |
| 8 [Atomic inline tokens][second] | 989 | 271,1036,854,294 | 288,1053,820,104 |

## Content and states

Use the literal values in the executable examples for all comparisons. Preserve punctuation, blank lines and trailing line breaks.

1. [Textarea][first] starts with `Hello 世界，this is GPUI component.` Compare all of `NOTES`.
   Show literal image links as text. Clip the second link at the lower edge. Scroll to the final demo sentence.
   Place small outlined Insert Text and Replace Text buttons at (418,568,70,20) and (496,568,83,20).
   Align the black `0:0` position with their center and the right field edge. No icons appear.
2. [No Wrap][first] shows the three long lines in `LONG` and a final newline.
   The first three lines start near y 706, 726 and 746. Clip each at the right edge. Scroll horizontally to read the ends.
   Keep the lower area blank. No buttons or icons appear.
3. [Auto Grow][second] uses `LONG` with the first `This` replaced by `Hello 世界 this`.
   The first logical line spans three display lines. The next spans two. Clip remaining content below and allow vertical scrolling.
   Reject horizontal clipping of wrapped words. No buttons or icons appear.
4. [Spell Check][second] shows `SPELL` on two lines. The second reads “what it guesses.”
   Only “Teh” has a red wavy underline. No menu or icon appears initially. Check the suggestion “the” on secondary click.
5. [Auto Grow with No Wrap][second] reads `Hello 世界，this is GPUI component.` on one line.
   No icons appear. Long lines scroll horizontally. Only an explicit newline adds a row.
6. [Submit on Enter (Chat)][second] leaves 25 pixels above the field inside the empty card.
   Show “Type a message, Enter to send, Shift+Enter for newline” on one line. No button, icon, count or message appears.
   After submission place each trimmed message in a muted rounded row above the field. Preserve internal line breaks.
7. [Paste Images (Composer)][second] places “Paste a screenshot, it lands as an attachment pill above.” near (271,853).
   Show “Paste a screenshot here, it becomes an attachment above” on one line. No initial pill or icon appears.
   After paste place FileText, title with detail below, then a small ghost Close button above the draft.
   Hover shows the same detail. Check removal by identity and text fallback in [the scenarios](../../features/03-story.md#scenarios).
8. [Atomic inline tokens][second] puts its description at (271,1012). Compare the exact [description](../../features/03-story.md#scenarios) and `TOKENS`.
   Start the first line near (299,1070). The second starts near (299,1090). Keep the smile at the first line end.
   Use four pale rounded chips in order. Pair SquareTerminal with /commit-pr, AtSign with Alice, Image with Image 1 and Sparkles with gpui-kit.
   Center four dark insertion icons near x 311,343,375,407 at y 1136. Use SquareTerminal, Image, Sparkles and AtSign in that order.
   Align the white Send label on black at (1045,1124,52,24).
   Put outlined Save draft and Restore draft at (288,1173,84,24) and (380,1173,103,24).
   Align empty Readonly and Disabled checkboxes at x 507 and 605 with the same row center.
   Place gray Text, References and Tokens labels at x 288 near y 1220,1269,1297. Start values at x 388.
   Show the raw two-line text, exact `REFS` ranges and matching chips. Wrap chips within the width. Hide Status initially.

## Empty prompt states

The first card includes screenshot rows 220 through 607. These 388 rows include both borders.
The [first capture][first] shows Textarea and Auto Grow populated. The [second capture][second] shows Auto Grow with No Wrap populated.
[TextareaStory][source] sets `Enter text here...` at lines 130, 166 and 191. Neither capture shows these fields empty.
Use the first text inset as the alignment reference. Check the [empty field steps](check.md#clear-and-retype) in both modes.

## Kit source dimensions

[TextareaStory][source] sets the first seven widths to 560 logical pixels. It uses full width for tokens.
It sets heights 320 and 200 for the first two fields. Their row settings are 10 and 6.
The story uses `gap_3` between sections and `gap_2` inside the first, chat and composer stacks.
Chat messages use `gap_1`. Growth spans one through five rows except spelling, which starts at two.
[TokenExample][tokens] grows from two through six rows. It uses `gap_4` between groups and `gap_1` between readout rows.
Each readout label spans 5.5 times the root font size. Source settings govern behavior beyond the captured states.

[first]: ../../../../design/explorer-review/reference/light/77-textarea.jpg
[second]: ../../../../design/explorer-review/reference/light/77-textarea-page2.jpg
Executable example file — `backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/textarea/spec.rs`
[source]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs
[tokens]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_tokens.rs
