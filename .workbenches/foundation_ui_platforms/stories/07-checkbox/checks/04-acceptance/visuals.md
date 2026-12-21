# Checkbox visual acceptance

Compare the [light capture][light] and [dark capture][dark] at their original 1141 × 1399 pixels.
Coordinates below estimate screenshot pixels from the top left. Each rectangle gives left, top, width and height.
The two captures share the same layout. Compare the panel at the same width and scale.
Use relative alignment at other widths. Scroll vertically to inspect every section.

## Shared measurements from Kit source

Read [the story][story], [section and toolbar layout][section] and [control paint][control].
The following dimensions use logical pixels at a 16-pixel root font size.

- Each section has a medium-weight heading above a muted extra-small description with a 4-pixel gap.
- Center the examples inside a rounded outline. Clip horizontal overflow at the outline. Wrap rows before content leaves the panel.
- Use a 24-pixel bottom margin and a 12-pixel story gap. Default horizontal spacing is 16 pixels.
- Leave 8 pixels between square and label. Center the indicator on the first line of text.
- Use a one-pixel border and a corner radius of at most 4 pixels. Clear boxes use input background and muted outlines.
- Fill selected and mixed squares with the primary color. Use its contrasting foreground for the Check and Minus icons.
- Place the icon one pixel from the top and left inside the border. Compare after the fade ends.
- In light appearance use dark text and dark selection fill on white. In dark appearance use light text and light fill on near-black.
- Keep headings, descriptions and help muted. Preserve the faint outline around each example in both appearances.

| Size | Square side | Icon side | Label font |
| --- | ---: | ---: | ---: |
| XSmall | 12 | 8 | 12 |
| Small | 14 | 10 | 14 |
| Medium | 16 | 12 | 14 |
| Large | 18 | 14 | 16 |

## Capture anchors at Medium

### Page and Size · [Light][light] · [Dark][dark]

The sidebar ends near x 254. The bold Checkbox title starts near (271, 60).
“Select one or more independent options.” starts near (271, 100). The divider sits at y 135.
Place one rounded, outlined “Size: Medium” control at (1020, 152, 105, 24), aligned with the right edge below.
Open it and check the four rows in table order. Only the current size has a check.
Reject four separate buttons, duplicate file groups, visible counters and extra examples in the reference area.

### 1. Default · [Light][light] · [Dark][dark]

At (271, 192), show Default above “Checked and unchecked options can be mixed freely.” at y 215.
The frame spans (271, 239, 854, 51), with about 16 pixels above and below the controls.
Center one row. The empty Product updates square starts at (540, 257). Its label starts at x 564.
Remember this device starts with a Check at (688, 257). Its label starts at x 712.
Reject stacked options at this width, reversed states, clipped labels and misaligned baselines.

### 2. Without label · [Light][light] · [Dark][dark]

At (271, 330), show Without label above “The label can be supplied by surrounding content.” at y 353.
The frame spans (271, 377, 854, 50). Center one empty square at (698, 402).
Reject visible label text, extra marks, a stretched box or an offset from either center axis.

### 3. Indeterminate · [Light][light] · [Dark][dark]

At (271, 467), show Indeterminate above “A group checkbox shows a dash while only some items are checked.” at y 490.
The frame spans (271, 514, 854, 126). Center the group as one vertical stack.
All files starts at (633, 532) with Minus. Its label starts at x 657.
Place README.md, Cargo.toml and main.rs at x 657 and y 557, 582 and 607 respectively.
Their labels start at x 681. Only README.md has a Check.
Kit indents the children 24 logical pixels and separates rows by 8 logical pixels.
Reject a Check for mixed state, any mark on clear files, uneven indentation, truncation or a fourth file.

### 4. Disabled · [Light][light] · [Dark][dark]

At (271, 680), show Disabled above “Both checked and unchecked values remain visible.” at y 703.
The frame spans (271, 727, 854, 51). Center the pair in a single row.
Checked starts at (597, 745) with a Check. Unchecked starts at (702, 745) with an empty square.
Kit uses a centered 512-pixel content width and a 24-pixel gap. Use muted labels.
Use half opacity for the selected fill, check foreground and empty outline.
Reject hidden boxes, full contrast, an extra locked file, wrapping at this width or changes after activation.

### 5. Labels · [Light][light] · [Dark][dark]

At (271, 818), show Labels above “Labels can wrap and include supporting content.” at y 841.
The frame spans (271, 865, 854, 180). Kit centers three 320-pixel rows inside a 512-pixel column with 20-pixel gaps.
Start all three clear squares at x 538. Align labels and muted extra-small help at x 562.
Kit separates label and help by 4 logical pixels.

- At y 883 show Automatic updates. At y 906 show “Download updates when the application is idle.”
- At y 939 show “Notify me when a new device signs in to my account”. Only “account” wraps to y 959.
- At y 993 show Accept the terms. At y 1015 show “Read the terms of service before continuing.”
- Underline only “terms of service”. Its destination is `https://github.com`.

Reject centered indicators between lines, help under the square, a clipped final word, overlapping rows or a link that changes selection.

## Evidence limits

The desktop checks compare named text, control bounds, painted square sizes, borders, corner radii, focus, accessible states and actions.
The heading check needs named section titles and descriptions. The current view lacks those names.
Inspect actual glyph paths, offsets, fade, font weights and sizes, color contrast, opacity and frame outlines in both captures.
Also inspect frame padding, toolbar placement, extra menu entries, text baselines, final word placement, link underline and clipping.
The desktop host does not expose these details together. A mixed accessible value alone cannot prove a visible Minus.
Record each mismatch with its section, theme, size and capture. Keep unobserved comparisons open.

[light]: ../../../../design/explorer-review/reference/light/14-checkbox.jpg
[dark]: ../../../../design/explorer-review/reference/dark/14-checkbox.jpg
[story]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs
[section]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L609
[control]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/checkbox.rs#L208-L420
