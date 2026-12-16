# Label visual checks

Use the [original light image](../../../../design/explorer-review/reference/light/39-label.jpg) at 1141 × 1399 pixels.
All image coordinates start at the top left. Rectangles give left, top, width and height in pixels.
Text coordinates refer to visible ink. Compression can change the edge shade.

## Page

The sidebar ends at x 254. The content starts at x 271 with a 16 pixel right margin.
Label starts at (272,61) in large bold black type.
The gray description starts at (272,99) and reads “Display concise text with hierarchy, highlighting, and masking.”
The outlined Options button occupies (1056,152,69,24). It opens one checkable item, Prefix Match. It starts clear.

Each white rounded card has a thin light gray outline. The first top edge measures gray 226 of 255 at x 350.
Each heading starts at x 272 above its smaller gray description. The next card starts 99 clear pixels below the previous card.
The inner examples start at x 538 with 267 pixels on each side.
Reject reordered, missing or extra sections, rows, icons and controls. Reject overflow, clipping and horizontal scrolling.

**Source dimensions** apply to the [section template](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L439)
and [Label story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L92-L248).
The centered row spans 560 pixels inside each outline. The sample spans 320 pixels.
The story uses gap_6 and each group uses mb_6. The template hides horizontal overflow.
It uses medium headings, extra small muted descriptions, gap_1 and the large theme radius.

## [Default](../../../../design/explorer-review/reference/light/39-label.jpg)

**Image**. Heading y 203. “Present primary text with optional supporting context.” starts at y 227.
Card (271,251,854,126). Three single lines start near x 538 at y 271, 307 and 344.
Read Account details, Company address Optional, then Workspace owner Administrator.
Optional starts at x 674. Administrator starts at x 678. Both use muted gray beside black primary text.
Reject icons, extra borders and secondary text on a separate line.

**Source**. The column uses gap_4. Only the last row uses semibold type. No action changes these rows.

## [Highlighting](../../../../design/explorer-review/reference/light/39-label.jpg)

**Image**. Heading y 428. “Find matching text across Latin and CJK content.” starts at y 452.
Card (271,476,854,168). The outlined field (538,493,261,32) shows Search labels in gray.
Mask starts at (815,503) in black beside the field. It starts clear. Neither control has an icon.
The rounded white box (538,541,320,86) contains Design system documentation at (556,561) and AAA中文BB at (555,593).
Both lines start black. Reject a second field, reversed rows, clipped characters or wrapping.

**Source**. The flexible field and Mask use gap_2. The column uses gap_4.
The box uses a one pixel theme border, large radius, p_4 and gap_3.
Only matching characters turn theme blue. Prefix Match excludes interior matches. Escape clears the field.
Mask replaces the lines with 27 and seven bullets. No highlight remains.

## [Layout](../../../../design/explorer-review/reference/light/39-label.jpg)

**Image**. Heading y 696. “Labels support alignment and natural wrapping.” starts at y 719.
Card (271,743,854,206). A pale rounded block occupies (538,760,320,108).
Start aligned begins at (555,779), Center aligned at (646,807) and End aligned at (758,835).
Below it, “Long labels wrap cleanly” starts at (539,889). “inside constrained layouts.” starts at (539,913).
Use regular black text. Reject truncation, extra lines, icons, controls and an inner outline.

**Source**. The block uses muted color at 40 percent opacity, large radius, p_4 and gap_2.
The column uses gap_4. The wrapping label spans 220 pixels with line height 1.5 times the root font size.

## [Masked](../../../../design/explorer-review/reference/light/39-label.jpg)

**Image**. Heading y 1001. “Reveal or conceal sensitive values in place.” starts at y 1024.
Card (271,1048,854,111). The rounded white balance box occupies (538,1065,320,77).
Available balance starts at (555,1087) in small gray type. $9,182.10 starts at (556,1105) in large black type.
The black Eye outline occupies (818,1098,14,10). Reject a filled button, extra icons, moving caption or clipped digits.

**Source**. Use a one pixel theme border, large radius and p_4. Center the two sides vertically and separate them.
The left column uses gap_1, muted text_xs and semibold text_2xl. The right ghost button switches to EyeOff for nine bullets.
Either control switches all three values together. Reveal restores the query matches.

## Manual evidence still required

Compare the original at the same viewport. Reject different sizes, margins, spacing or placement at each anchor.
The desktop observer reads named bounds and accessible text. It cannot verify font weight, glyph color, opacity, radius or outline thickness.
Inspect the placeholder, actual icon paths, painted highlights, bullet counts, exact line breaks and clipping in captures.
Check Escape separately. The driver supports presses and text input only.
Check unnamed accessibility nodes for leaks. The original shows only the initial light state.
Record missing dark, narrow, menu, highlight and masked references separately. Never substitute an Explorer capture as the expected image.
