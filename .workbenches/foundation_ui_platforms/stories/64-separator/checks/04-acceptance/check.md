# Separator gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/61-separator.jpg)

Use the [image measurements](visuals.md) for all three groups.
Run the six cases in `tests/acceptance/controls/separator` on the simulated Mac desktop.
Record local and in-process server results separately. Registration and execution remain with the coordinator.

Before opening the result, check that the field contains “separator” and the filtered list shows Separator.
Verify that its detail is still closed. Record this intermediate state manually in both modes.
Open the result once. Confirm the Separator title and the three ordered groups.
Start each reading case with that detail open.

| Gallery example | Existing case | Compare |
| --- | --- | --- |
| Open Separator | open_separator | Ordered captions, passive content, card bounds and obsolete controls |
| Read the vertical row | vertical_row | Four centers, heights and upright label positions |
| Read the compact example | compact_example | Text order, line, two dividers, alignment and lack of actions |
| Compare the visible headings and descriptions | headings_and_descriptions | Exact pairs, alignment, size order and spacing |
| Read the four rules in each example | four_rules | Label positions, line lengths, solid coverage, dash intervals and contrast against the fill |
| Read the supporting sentence | supporting_sentence | Complete text, smaller height, muted color and alignment |

The driver uses proposed element names. Confirm their mapping during implementation.
Allow two logical pixels for layout rounding. Check stroke coverage at pixel centers outside the label padding.
A missing painted rectangle fails the stroke check. Vector paths need a separate paint observation.

## Manual paint check

1. Open Components on the Mac. Choose the light theme and English.
2. Search for Separator. Open its detail at 1141 × 1399 pixels. Repeat for each delivery mode.
3. Capture the page at the reference scale. Align the three frames with the [image anchors](visuals.md#image-anchors).
4. Magnify without smoothing. Sample the five [stroke and background pairs](visuals.md#light-stroke-measurements) with a pixel inspector.
5. Apply the documented contrast limits. Compare both sides of each label. Expect the same pale color on each side.
6. Check four painted pixels followed by two white pixels on both axes. Inspect three cycles outside each mask.
7. Check eight clear pixels beside horizontal labels and four above and below vertical label boxes.
8. Inspect both spaces in the Docs row. Verify one short dashed divider per space and no overlap with text.
9. Inspect vector strokes in the final capture. A rectangle observation alone cannot confirm their final color or clipping.
10. Record the mode, image, positions, channel values and differences. Keep unresolved strokes open.
11. Switch to dark appearance. Compare each rule with the active border color and each mask with the active background.
12. Do not apply the light thresholds to the dark theme.

## Open visual checks

- Compare actual font families, weights, glyph sizes, baselines and colors with the light image.
- Check the white fill, corner radius, outline thickness and color of each card.
- Verify complete label masks and the clear space around each label. Inspect vector dashes directly.
- Confirm both compact dividers against source. Their exact painted height remains unknown.
- Check clipping, wrapping and horizontal overflow. Look for extra unnamed rules and decorative images.
- Check for extra content outside the observed caption range and pointer-only behavior.
- Check dark theme tokens separately. No dark Kit image exists for this story.
- Verify focus traversal in the separate base fixture. The gallery has no Before or After controls.
