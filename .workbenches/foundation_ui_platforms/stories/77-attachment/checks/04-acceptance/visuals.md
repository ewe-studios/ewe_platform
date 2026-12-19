# Attachment visual checks

## Measurement guide

Use the original Kit images below. Each measures 1141 × 1399 pixels.
Measured coordinates start at the upper left. The first value runs right. The second runs down.
The numbers approximate visible edges in compressed images. Compare the same crop and scroll position.
The page heading starts near (271, 61). Its description starts near (272, 99). The divider crosses row 135.
Both remain above the scrolling content. The continuation moves the examples up by 319 pixels.
Compare the five section descriptions in [case 18](../../features/03-story.md#scenarios). Check the English page description separately in case 21.

## Kit source dimensions

A root em (rem) equals the root type size. The dimensions below assume 16 pixels per rem.
These are design values from Kit, separate from the measurements above and below.
See [source links](../../research/01-source.md) and [section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445).

Apply these rules to all five sections.

- Align each medium-weight heading left. Put its muted extra-small description four pixels below it. Allow wrapping.
- Center the content within a rounded outline. Limit the inner group to 680 pixels. Clip horizontal overflow.
- Leave 24 pixels below each group and 16 pixels between groups.
- Use a light background and dark foreground in light mode. Reverse the contrast in dark mode.
- Use a rounded one-pixel theme border around each card. Use a destructive border for failures.
- Keep the filename on one medium-weight line. Put muted metadata two pixels below it. Truncate both lines inside the card.
- Use 1.25 line spacing. Use destructive text for a failure description. Keep the retry action separate.
- Use Medium dimensions from Sizes unless specified. A removable card reserves six pixels above and at its trailing edge.
- Reject extra or missing sections, cards, icons or controls. Reject reordered items, shifted alignments, wrong sizes and overlapping metadata.

## Composer

[Light](../../../../design/explorer-review/reference/light/05-attachment.jpg) · [Dark](../../../../design/explorer-review/reference/dark/05-attachment.jpg)

Measured heading (272, 156). Frame near x 271–1121 and y 203–306. Cards start near (358, 230).
The row shows four square images, one complete file and part of the next file.
Do not fit all eight into the frame by shrinking them.

Kit uses one horizontal scrolling row with 12-pixel gaps and four pixels of vertical padding.
Fade only edges with hidden items over 24 pixels. Keep all eight samples in [case 9 order](../../features/03-story.md#scenarios).

1. Show the blue and yellow `sdk.svg` image in a 56-pixel square.
2. Keep the image. Add a 35% black tint and a centered white 20-pixel ring at 62%. Omit the bottom bar.
3. Use a 55% black tint and a 12-pixel destructive RefreshCw arrow in a 24-pixel surface circle.
4. Use the same failure tint with white Ban instead of Retry.
5. Show FileText, Q3 statement.pdf and “PDF · 1.2 MB”.
6. Keep that name. Show a primary ring, “Uploading · 62%” and a two-pixel bottom bar filled to 62%.
7. Keep that name. Show RefreshCw, “Upload failed”, a dot and Retry.
8. Show accessibility-review-and-keyboard-navigation-findings.xlsx with “Exceeds 20 MB limit” and Ban. Truncate the name. Never show Retry here.

Hover reveals a 20-pixel round Remove button with a 10-pixel foreground Close cross at the upper trailing corner.
Verify exact tooltips and messages in cases 2–4, 10–13 and 19. Remove keeps all eight samples unchanged.

## Lifecycle

[Light](../../../../design/explorer-review/reference/light/05-attachment.jpg) · [Dark](../../../../design/explorer-review/reference/dark/05-attachment.jpg)

Measured heading (272, 350). The description wraps. Frame y 413–718. The wrapper center lies near x 698.
The first two card borders start near x 579. The last two start near x 582.
Card tops fall near y 436, 510, 578 and 646. The continuation shows the last three at 191, 259 and 327.
Kit reserves six pixels above and to the right of the first two cards.
The wrappers measure 238 × 62, 238 × 62, 232 × 56 and 232 × 56 at the reference scale.
Center the wrappers. Leave 12 pixels between them. The visible border gaps measure 18, 12 and 12 pixels.

1. Show FileText and meeting-notes.pdf above “Ready to upload”. Use a dashed border.
2. Show a primary spinner and design-assets.zip above “Uploading”. Show no percentage, ring or bar.
3. Show a primary spinner and transcript.pdf above “Processing document”. Reverse the primary shimmer with spread 0.45.
4. Show a success-green CircleCheck and published-report.pdf above “Uploaded · 1.8 MB”.

Only the first two cards reveal Remove. Reject a retry arrow or a determinate progress indicator in this stack.

## Preview card

[Light](../../../../design/explorer-review/reference/light/05-attachment.jpg) · [Continuation](../../../../design/explorer-review/reference/light/05-attachment-page2.jpg) · [Dark](../../../../design/explorer-review/reference/dark/05-attachment.jpg)

Measured heading (272, 762). Frame y 810–1006. One centered card spans about x 638–757 and y 827–989.
The continuation shows the same frame at y 491–687.
The colored image occupies approximately x 647–748 and y 845–924. Keep the artwork proportions within its square slot.
Use a 120-pixel card, eight pixels of padding and a ten-pixel gap before metadata.
Put sdk-preview.svg above “SVG · 1280 × 720”. Allow ellipses without changing the full values.
Inset the extra-small ghost Open button 12 pixels from the top and trailing edges.
Reject a separate action row, Close cross or double notification. Check the two distinct clicks in cases 6 and 16.

## Sizes

[Continuation](../../../../design/explorer-review/reference/light/05-attachment-page2.jpg) · [Dark partial view](../../../../design/explorer-review/reference/dark/05-attachment.jpg)

Measured continuation heading (272, 735). Frame y 779–1080. Card tops near y 802, 884, 958 and 1024.
Center four complete chips in a column with 12-pixel wrapper gaps. Each has FileText and hover removal.
Use the exact names and metadata from case 20. Reject uniform icons or type when the card shrinks.

Kit source values in pixels at the stated root size follow. Padding lists leading and trailing space.

| File | Card | Media square | FileText | Padding | Gap | Title / detail |
| --- | --- | --- | --- | --- | --- | --- |
| large.pdf | 272 × 64 | 44 | 24 | 10 / 16 | 12 | 14 / 13 |
| medium.pdf | 232 × 56 | 38 | 20 | 8 / 12 | 10 | 13 / 12 |
| small.csv | 200 × 48 | 32 | 16 | 6 / 8 | 8 | 12 / 11 |
| xsmall.txt | 176 × 40 | 28 | 14 | 4 / 6 | 6 | 11 / 10 |

## Custom style

[Light continuation](../../../../design/explorer-review/reference/light/05-attachment-page2.jpg)

Measured heading (272, 1125). Frame y 1172–1329. The wide chip starts near (358, 1189).
The tile below it spans about x 670–725 and y 1257–1312.
Fill the inner width with one accent chip. Use the theme radius and a 50% accent border.
Use primary FileText on a 12% primary media fill. Use primary custom-theme.json above muted “JSON · 16 KB”.
Leave 12 pixels before the centered 56-pixel square. Center foreground Play over the intact sdk.svg image.
Reject side-by-side placement, a replacement play tile or a remove action.

## Manual comparison procedure

1. Open Attachment in English in each delivery mode. Set the root type size to 16 pixels.
2. Capture the first view at 1141 × 1399 pixels in each theme. Align the divider with row 135.
3. Compare frame edges and text against the matching first image. Check the dashed pending outline and solid remaining outlines.
4. Center a guide at x 698. Compare the Lifecycle wrappers and border gaps above. Reject a shared left edge.
5. Magnify each uploading media slot. Check a three-pixel stroke over a track at 20% opacity.
6. Check that the filled arc covers 62% of the circle, or 223.2 degrees. Reject a rotating indeterminate arc.
7. Compare white on the image with primary on the file. Only the file has the bottom bar.
8. Scroll Composer to each end. Verify a fade only toward hidden samples. Read each hover message in cases 10–12 and 19.
9. Move from the heading to each sample and back. Check the 14 eligible controls in examples 22–49.
10. Check the surface fill, border, small shadow and centered cross. Reject persistent controls. Check the five exclusions in examples 50–54.
11. Click once per action in separate fresh views. Count notifications before they disappear. Match cases 2, 3, 6, 13 and 16.
12. Observe Lifecycle twice during animation. Both spinners must rotate. Only the transcript uses the reversed custom highlight.
13. Scroll down 319 pixels in light mode. Compare the preview frame, four sizes and custom stack with the continuation.
14. Compare the ellipses, media crops and Play overlay. The artwork must remain visible behind Play.
15. Record mode, theme, capture and each difference. Mark missing evidence as unverified.

[Kit ring paint](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/progress/progress_circle.rs#L90-L121)

## Direct inspection still required

- Compare absolute page coordinates, outer margins, frame outlines, corner radii, exact font weight, size, line spacing and ellipses.
- Compare theme colors, tints, shadows, fades, dashed pending stroke, bar paint, ring arc and spinner motion.
- Inspect artwork identity, scaling, clipping, overlay paint order, tooltip placement and the shimmer direction, spread and color.
- Inspect the paint of each hover control and check the absence of extra unnamed items and duplicate transient notifications.
- The images omit the scrolled row end, active tooltips, notifications and dark Custom style. Use Kit source for these states.
- The desktop driver measures named parts. It cannot establish those paint details or count arbitrary unnamed children.
