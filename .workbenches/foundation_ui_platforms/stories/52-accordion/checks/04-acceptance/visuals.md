# Accordion visual comparison

Use the [original light Kit image](../../../../design/explorer-review/reference/light/02-accordion.jpg).
It measures 1141 × 1399 pixels. Positions below use the top left as zero.
Image measurements include both end pixels. Text positions describe visible ink, not layout boxes.
The [Kit story](../../research/01-source.md) defines the layout units and the [gallery cases](../../features/03-story.md#scenarios) define the actions.

## Page and toolbar

[Light image, page and toolbar](../../../../design/explorer-review/reference/light/02-accordion.jpg)

- **Image measurements**. The navigation divider sits at x 254. Both section boxes span x 271–1124, with 16 pixels on each side.
  The bold Accordion title starts near (271, 61). The muted description starts near (271, 100).
  The toolbar spans about x 952–1124 and y 152–175. Its two buttons share an edge.
- **Kit layout**. Place “The accordion uses collapse internally to make it collapsible.” below Accordion.
  Right-align “Size: Medium” then “Options” in a compact, rounded group with a thin gray outline.
  Use dark labels on white. Wrap the toolbar when space runs out. Keep menus closed initially.
  Size lists XSmall, Small, Medium and Large. Check only Medium.
  Options lists Multiple, Icons, Disabled and Bordered. Clear all four.
  Stack Default above Custom style. Use medium weight section headings and muted small descriptions.
  Center the examples inside rounded outlines. Clip horizontal overflow inside each section. Let the page scroll vertically.

## Default

[Light image, Default](../../../../design/explorer-review/reference/light/02-accordion.jpg)

- **Image measurements**. Default starts near (272, 203). “Expand one item at a time by default.” starts near (272, 226).
  The section outline spans y 251–520. The centered group spans x 458–937. Each side has 187 pixels of space.
  Header ink starts near x 471 at y 282, 399, 439 and 479. Chevron centers sit near x 920.
  The open answer starts near x 470 at y 313, 336 and 359. Separators cross y 384, 424 and 464.
- **Kit layout**. Use a 480 pixel group. Start without an outer card border. Keep one thin separator between rows.
  Use the accordion background, dark medium weight headers, regular answers and muted trailing chevrons.
  Medium uses 0.875 root font units, 12 pixels of horizontal inset and 8 pixels of vertical inset at a 16 pixel root.
  XSmall, Small and Large use horizontal insets of 6, 8 and 16 pixels and vertical insets of 4, 6 and 12 pixels.
  Bordered adds a rounded one pixel outline around the group and clips the corners.
  Icons adds Info, Inbox and Moon before the first three titles. Start without them.
  Rotate the trailing down chevron half a turn for an open answer. Hide it on disabled headers.
  Wrap answers inside the group. Collapse hidden answers without leaving a gap.

| Header in display order | Initial state | Answer |
| --- | --- | --- |
| Is it accessible? | Open | Yes. Each item is a button with an aria-expanded state, so screen readers announce whether the section is open, and the whole group can be reached with the keyboard. |
| Can it hold any content? | Closed | An item takes any element as its content, not just text. The height animation measures whatever you put in it. |
| Is it animated? | Closed | Yes. Expanding and collapsing animates the height of the content, and the chevron rotates to follow. Items below move along with it. |
| Disabled item | Unavailable | Never show “This item cannot be expanded.” |

Place Switch and Or a Checkbox in one row below the content answer. Leave 12 pixels above and 16 pixels between controls.
Both stay clear after activation. The disabled row has no icon at either end.

## Custom style

[Light image, Custom style](../../../../design/explorer-review/reference/light/02-accordion.jpg)

- **Image measurements**. Custom style starts near (272, 572). There is no description. The section spans y 601–873.
  The tinted frame spans about x 458–937 and y 618–856. Its inner card spans about x 463–932.
  Icon tiles start near x 476 at y 632, 762 and 811. Titles start near x 517 at y 642, 772 and 821.
  The New outline spans about x 640–675 and y 639–656. Chevron centers sit near x 914.
  Account text starts near x 516 at y 678, 701 and 724. Separators cross y 753 and 802.
- **Kit layout**. Center a 480 pixel frame. Use a one pixel border and four pixels of padding.
  Use the secondary background and border colors at half opacity. Double the large corner radius.
  Keep the white rounded inner card bordered. Clip overflow at rounded edges.
  Use 48 pixel headers with eight pixels above and below each 32 pixel rounded tile.
  Center a small muted icon in each tile. Leave eight pixels before each dark semibold title.
  Place the small green outlined New tag eight pixels after Account Settings. Center the tag vertically.
  Use muted wrapping answers with 52 pixels of left padding, zero top padding and 12 pixels below.
  Align answers under titles. Keep the same chevron rules as Default.

| Icon | Header | Initial state | Answer |
| --- | --- | --- | --- |
| Settings | Account Settings | Open | Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here. |
| Eye | Privacy & Security | Closed | Control who can see your profile and how your data is used. |
| Info | Help & Support | Closed | Browse the documentation, or get in touch with the support team. |

## Rejection checks

Reject missing, extra, repeated or reordered sections, headers, menu choices, controls, icons and tags.
Reject unequal group widths, shifted centers, overlapping rows, clipped text, incorrect insets or an answer under its icon.
Reject a border change, size change or hidden settings icon in Custom style when changing Default.
Reject changes in either group after an unavailable header receives input.

## Separate visual checks

The simulated desktop checks named bounds, image keys, text, outlines and state.
Inspect the actual glyph shapes, chevron rotation, font faces, weights, line breaks, colors, opacity and radii separately.
Check separator paint, tag color, toolbar seams, menu clipping, narrow wrapping, scrolling and extra unnamed elements visually.
Check animated height, moving neighbors and intermediate frames with motion enabled.
The light image shows the initial state only. No dark image or open menu image accompanies this story.

## Inspect the custom frame, New tag and answer inset

1. Open Accordion in English. Use the light theme, Medium size and the initial open answers.
2. Compare the [original image](../../../../design/explorer-review/reference/light/02-accordion.jpg) at its native resolution. Align the two section outlines before comparing details.
3. Inspect the horizontal strip at y 700. The image is white at x 455 and x 480.
   At x 460 the red, green and blue channels each measure 239. This sample lies inside the tinted rim.
   Follow the rim around all four corners. Reject a square edge, a missing side or a solid gray inner card.
4. Enlarge the New tag near (640, 639). Follow its green line around all four sides.
   Check for small rounded corners and green letters on the white card. Reject a filled badge or plain text.
5. Note the left edge of the accessibility answer near x 470. Enable Icons in Options.
   Info moves the title right. The answer stays 12 pixels from the group edge. Disable Icons and compare again.
6. Repeat in both delivery modes. Record the frame, tag and answer separately with a capture of each state.

The [Kit light theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json)
uses [neutral-200 and green-500](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json).
The source frame fill and border use `#E5E5E5` at half opacity. The small outlined tag uses `#22C55E` over a transparent background.
The image contains blended, compressed pixels. Compare the source colors before blending and the visible result separately.
The driver checks paint commands. Inspect the final composited rim, corner joins and tag lettering manually.
