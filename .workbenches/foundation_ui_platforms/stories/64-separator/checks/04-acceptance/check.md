# Separator gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/61-separator.jpg)

Use the [image measurements](visuals.md) for all three groups.
Run the six cases in `tests/acceptance/controls/separator` on the simulated Mac desktop.
Record local and in-process server results separately. Registration and execution remain with the coordinator.

| Case | Compare |
| --- | --- |
| open_separator | Ordered captions, passive content, card bounds and obsolete controls |
| vertical_row | Four centers, heights and upright label positions |
| compact_example | Text order, line, two dividers, alignment and lack of actions |
| headings_and_descriptions | Exact pairs, alignment, size order and spacing |
| four_rules | Label positions, line lengths, solid coverage and dash intervals |
| supporting_sentence | Complete text, smaller height, muted color and alignment |

The driver uses proposed element names. Confirm their mapping during implementation.
Allow two logical pixels for layout rounding. Check stroke coverage at pixel centers outside the label padding.
A missing painted rectangle fails the stroke check. Vector paths need a separate paint observation.

## Open visual checks

- Compare actual font families, weights, glyph sizes, baselines and colors with the light image.
- Check the white fill, corner radius, outline thickness and color of each card.
- Verify complete label masks and the clear space around each label. Inspect vector dashes directly.
- Confirm both compact dividers against source. Their exact painted height remains unknown.
- Check clipping, wrapping and horizontal overflow. Look for extra unnamed rules and decorative images.
- Check for extra content outside the observed caption range and pointer-only behavior.
- Check dark theme tokens separately. No dark Kit image exists for this story.
- Verify focus traversal in the separate base fixture. The gallery has no Before or After controls.
