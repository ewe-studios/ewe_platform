# Image visual comparison

Compare Local and signed Server separately. Use English and the light theme at 1141 × 1399.
Scalable Vector Graphics (SVG) describes the picture. The uniform resource locator (URL) identifies the remote file.

## Page header

[Light Kit image, 1141 × 1399](../../../../design/explorer-review/reference/light/35-image.jpg)

The following measurements use screenshot pixels from the upper left. Bounds include the last pixel.
Text bounds measure visible ink. Compression changes the sampled colors slightly.

- The sidebar ends at x 254. The selected Image row has a pale gray rounded background near y 539–566.
- The white page starts at x 255. The text column starts at x 271, with a 16 pixel inset.
- Read **Image** first. Its large bold near-black letters occupy x 272–337 and y 61–83.
- Read “Image and SVG image supported.” below it. Regular gray letters occupy x 272–512 and y 99–114.
- A light gray horizontal rule crosses the page at y 135. Keep both lines left aligned and uncut.
- Reject a duplicate title, a missing subtitle, a wrapped line at this size or a misplaced rule.

## Remote SVG

[Light Kit image, only section](../../../../design/explorer-review/reference/light/35-image.jpg) · [Kit source](../../research/01-source.md)

### Screenshot pixels

| Item in reading order | Bounds and appearance |
| --- | --- |
| Remote SVG | Medium gray heading at x 272–361, y 156–167. |
| Loads and renders an SVG from a remote URL. | Smaller regular gray text at x 272–532, y 178–187. Both lines use approximately #696969. |
| Example container | White rounded rectangle at x 271–1124, y 203–416. The thin outline samples near #E2E2E2. |
| Inner frame | White rounded rectangle at x 458–937, y 220–399. The light gray outline sits 187 pixels from each side and 17 from each end. |
| Illustration | Center near (698, 310). Visible colored marks and darker guides span approximately x 621–773, y 263–353. |
| Left symbol | White Python symbol on blue near #3B83FC. The square spans approximately x 636–705, y 273–345. |
| Right symbol | White Rust gear and letter on gold near #F8CE24. The circle extends to x 764 and overlaps the blue shape. |

Check the diagonal hatching at the left and the guides above, below and across the shapes.
Keep the dark vertical dimension line and end marks at the right. Leave the remaining page blank.
There is no image action, chart, caption, navigation row or missing-image marker. Toolbar zoom belongs to the shell.

### Source dimensions and behavior

Kit uses a medium heading and extra-small muted description with gap_1.
The section helper centers the content, rounds the outline and hides horizontal overflow.
The 480 × 180 frame uses the large theme radius and a one-pixel theme border.
Kit centers the picture on both axes. Its h_24 height is 96 at the reference scale.
The 397 × 242 source gives a width of about 157.49 and a vertical inset of 42.
The picture includes transparent space. Do not stretch the visible shapes to fill its bounds.

Resize to 640 × 760 and then 1320 × 1000. Check all four edges at each size.
Reject an offset center, square picture, clipped guides, absent border, sharp corner or changed proportions.
Reject a local search icon, missing symbol, reversed colors, repeated artwork or additional section.

### Evidence still required

The desktop tests compare names, text order, bounds, border geometry, source, file fingerprint, fallback and known extra controls.
Review captures for actual painted symbols, line visibility, color, font weight, glyph spacing and the outer container.
Check sidebar selection, header divider, exact margins, blank space, unexpected unnamed sections and clipping in the captures.
Verify remote retrieval separately. File identity cannot establish network delivery or successful paint.
Only a light reference exists. Record dark theme observations separately.
