# Introduction visual checks

Use the original light captures at 1141 × 1399 pixels each.
Coordinates start at the upper left. Each range includes both ends.
Text bounds measure visible ink. Compression changes edge colors slightly.
Colors below are samples from the images. They are not theme tokens.
The [Kit article](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/README.md) supplies exact text, punctuation, image sources and links.
Use the [12 examples](gallery.feature) for the action order and results.

## Source dimensions

[WelcomeStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/welcome_story.rs) sets panel padding to zero.
The selectable Markdown view scrolls and uses `px_4` on both sides.
The article requests a logo width of 112. Its visible mark occupies only part of that box.
Kit disables the zoom control.

## Measured screenshot pixels

Apply these defaults to every row below.
The white pane starts after the gray divider at x 254. Content spans x 271–1124 with 16 clear pixels on each side.
Body text uses a dark proportional face with about 16 pixels of ink and 26 pixels between lines.
Align text left. Use no surrounding card, border or icon unless the row specifies one.
Keep the header above y 135. Clip scrolling content between that rule and the status strip at y 1370.
Do not shrink the article to fit one screen.

| Section and original | Geometry, content and state |
| --- | --- |
| [Fixed heading][first] and [scrolled heading][second] | Bold Introduction at x 272–402, y 61–78. Gray description at x 272–789, y 100–114. Use the exact Introduction sentence in case 12. The selected Introduction row stays shaded in the left rail. No zoom, open or reset button. |
| [Brand][first] | Center both items at x 698. The dark angular G has a blue inner stroke near #3881f8. Ink spans x 656–739, y 150–233. Bold GPUI Kit spans x 666–729, y 300–311. Leave the white gap intact. |
| [Languages and badges][first] | Underline English and 简体中文 with a vertical separator at y 337–352. Keep three badges on one line at y 369–388. Build Status spans about x 271–361, Docs 365–451 and Crates.io 455–556. Preserve the workflow glyph, green passing state, green passing documentation and blue v1.0.0 in this capture. Check link targets separately in case 5. |
| [Opening prose][first] | The single line “Build fantastic, high-performance desktop apps with Rust and GPUI.” starts at y 414. The paragraph from “GPUI Kit is” through “extension runtime.” occupies four lines at y 452–545. Documentation and the underlined https://gpui-kit.com follow at y 568–583. |
| [Dependency example][first] | Full width rounded block at y 600–706. Use #f5f5f5 fill and a thin pale edge. Place the small gray text label at upper right. The three monospace rows start near x 289 at y 634, 655 and 676. Preserve the tree branches, labels and aligned explanations. |
| [Dependency notes][first] | The paragraph from “gpui-kit pins” through “styled catalog.” fills y 725–792. Use shaded inline code for crate names. The next two lines at y 815–853 contain the underlined recipe link before Features. |
| [Features][first] and [continuation][second] | Bold heading at y 903–917. Bullets start at x 281 and labels near x 294, y 937. Use bold labels, regular descriptions and hanging indents. Keep all 15 entries in case 10 order. Code Editor crosses the lower edge. The second view starts with the JavaScript Extensions tail and Cross Platform at y 166–181. |
| [Architecture][second] | Bold Framework Architecture at y 227–242. Bold Three layers. One ecosystem. at y 266–283. Three regular lines at y 297–364 explain component, base and shell with inline code. |
| [Layer table][second] | Rounded outer frame at y 381–585. Vertical rules at x 271, 521, 823 and 1124 give 29%, 35% and 35%. Thin #e5e5e5 lines separate rows at y 420, 459 and 522. Use a #fafafa header with three code labels. White cells wrap the nine values in case 2. Inset cell text about 14 pixels. |
| [Diagram][second] | Leave 12 white rows below the table. Use a full width rounded #f5f5f5 block at y 598–1040 with a small gray text label at upper right. Preserve monospace spaces and arrows. APPLICATION branches to three boxes across x 322–800. They converge on gpui-base and GPUI near x 557. Keep the open space on the right. |
| [Quotation and guidance][second] | Pale vertical rule at x 271, y 1053–1078. Indent “Behavior belongs to the foundation. Presentation belongs to the application.” to x 289. The paragraph at y 1097–1164 emphasizes each crate. The next line at y 1187–1202 underlines shadcn. |
| [Ecosystem table][second] | Top at y 1219. Rules at x 271, 604 and 1124 give 39% and 61%. Match the first table colors. Gray header labels read GPUI Kit ecosystem and Web ecosystem. Separate the three rows in case 7 at y 1258, 1297 and 1336. The last row touches the clip. Keep the narrow gray scroll thumb at x 1131–1136, y 372–568 in this state. |

[first]: ../../../../design/explorer-review/reference/light/01-introduction.jpg
[second]: ../../../../design/explorer-review/reference/light/01-introduction-page2.jpg

## Coverage limits and rejection checks

Neither image shows the rest of the article. The [article source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/README.md#showcase) defines the order from Showcase through License.
Case 11 checks the headings and subheadings. No local image establishes their positions, colors, gaps, icons, borders or wrapping.
No image establishes dark mode, hover, keyboard focus, selection color or narrow layout.

Reject missing, repeated, extra or reordered sections, icons, links, bullets, columns or rows.
Reject a stretched mark, centered body copy, equal table columns, collapsed diagram spaces, clipped links or a moving header.
Inspect type weight, glyphs, underlines, exact ink bounds, badge artwork and colors, line breaks, rules, corner shapes and scrollbar paint manually.
Check highlight extent across lines, adjacent unselected characters and contrast during scroll manually.
Clipboard checks establish the selected text only. Image source checks cannot establish successful decoding or painted pixels.
Capture both states in each delivery mode before claiming a visual match.

## Exact article content by section

Use the pinned text for the descriptions as well as the labels.
The links below point to the same revision as the gallery source.

- [Opening and dependencies source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/README.md#L1-L32) and [capture][first].
- [Features source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/README.md#L34-L50) and [capture][first].
- [Architecture and comparison source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/README.md#L52-L106) and [capture][second].
