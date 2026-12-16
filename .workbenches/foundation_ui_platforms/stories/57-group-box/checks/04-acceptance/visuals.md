# GroupBox visual checks

## Measured light capture

[Original Kit image](../../../../design/explorer-review/reference/light/32-groupbox.jpg) measures 1141 × 1399 pixels.
Coordinates start at the top left. Each rectangle gives left, top, width and height in screenshot pixels.
Read glyph positions as approximate ink edges. Compression affects the sampled colors.

The white page starts at x 255. The bold GroupBox heading starts near (271, 61).
The muted sentence at (271, 100) reads “A styled container element that with an optional title to groups related content together.”
A rule separates the header at y 135. The five muted medium headings align at x 271.
Each rounded white frame spans x 271 to 1125. The centered 512 pixel column leaves 171 pixels on each side.
Frames have thin light gray edges. The top edge at (600, 465) samples #e0e0e0.
Use these common checks for every section. Reject heading icons, horizontal overflow, reordered sections and missing or extra rows.
Reject a stretched column, unequal side margins, clipped labels or displaced controls.

### 1. [Default](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

- Heading y 155. Frame (271, 184, 854, 201). The muted Email notifications title starts near (442, 205).
- Keep the inner area white and borderless. Three clear rounded squares measure 16 × 16 at x 442 and y 238, 271 and 304.
- Regular dark labels start at x 466. Read All activity, Product updates and Account activity in order.
- Save preferences fills (442, 336, 512, 32). Center its small white bold label on a rounded dark button, sampled #171717 at (525, 355).
- Reject checkmarks at startup, an extra button icon, a second outline or a short button.

### 2. [Filled](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

- Heading y 437. Frame (271, 465, 854, 245). The muted Contributions & activity title starts near (442, 486).
- The rounded fill occupies (442, 514, 512, 149). It samples #f3f3f3 at (500, 521). No inner stroke appears.
- Regular dark labels start at x 458. Read “Make profile private and hide activity” and “Include private contributions on my profile”.
- Right-align 36 × 20 switches at x 902 and y 533 and 575. White knobs sit right on dark and left on gray respectively.
- Center the small bold white Save label on the dark rounded button (458, 614, 480, 32). No icon appears.
- The smaller muted footer starts near (442, 677). It reads “Private contributions never reveal repository names.”
- Reject a footer inside the fill, reversed knobs, a left-aligned switch or a button wider than the inset rows.

### 3. [Outlined](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

- Heading y 761. Frame (271, 790, 854, 175). Muted Appearance starts near (442, 811).
- The rounded white outline occupies (442, 839, 512, 109). Its top edge samples #e1e1e1 at x 515.
- Stack 16 pixel circles at x 459 and y 857, 886 and 915. Align regular dark Light, Dark and System labels at x 483.
- Only System has a dark disk with a white checkmark. Reject dots, multiple checks, a horizontal row and any save button.

### 4. [Without Title](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

- Heading y 1017. Frame (271, 1045, 854, 94). The rounded white inner outline occupies (442, 1062, 512, 60).
- The single regular dark label “Make profile private and hide activity” starts near (459, 1086).
- Align the on switch (901, 1082, 36, 20) with the row center. Its white knob sits on the right of a dark track.
- Reject a second heading, blank title row, extra icon, footer, second switch or save button.

### 5. [Custom Style](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

- Heading y 1191. The frame starts at (271, 1219). A rounded pale gray block starts at (442, 1236) and spans 512 pixels.
- The muted semibold title “This is a custom style” starts near (474, 1258).
- The inset rounded outline starts at (462, 1284) and spans 472 pixels. Its top samples #e2e2e2 at x 512.
- Dark regular text starts near (480, 1304). Use monospace for `title_style` and `GroupBox`. Keep the following line breaks at this size.

```text
You can use title_style to customize the style of the
title. And any style in GroupBox will apply to the content
container.
```

- The status bar covers the lower edge at y 1370. Scroll to check the end. The image gives no full height.
- Reject missing words, literal backticks, an interactive control, an icon, a flush border or truncated text.

## Source dimensions

[Section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445)
centers the wrapping row, hides horizontal overflow and uses large rounded corners.
The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L67-L205)
uses `w_128` and `gap_6`. Each section adds `mb_6`.
The [group](../../research/01-source.md) uses a 1.25 title line height and 16 pixel child gaps at the reference scale.
Default has a 16 pixel title gap. Filled and outlined groups use a 12 pixel title gap and 16 pixel padding.
The footer gap is eight pixels. Standard outlines use one pixel.
Custom Style uses extra large corners, 20 pixel outer padding and 12 pixel horizontal title padding.
Its title line height is 1.0. The two-pixel content border encloses 16 pixel horizontal and 12 pixel vertical padding.

## Manual evidence still required

Compare the exact frame edges, colors, corner radii, border thickness, font weights, line heights, code spans and wrapping.
Check the painted checkbox marks, radio checkmark, knob positions, unnamed icons, clipping and scroll reach.
Check the gallery theme before and after Light, keyboard focus movement, transient messages and separate dialogs.
The light image cannot establish dark colors or the last lower edge. No dark GroupBox reference is available.
