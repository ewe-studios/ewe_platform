# Tag gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/76-tag.jpg)

[Section measurements and manual checks](visuals.md)

Run each case in Local and signed Server modes with a 16 pixel root font and room for the full Colors block.
Use the desktop fixtures in `tests/acceptance/controls/tag` under the component explorer.
The proposed observation names are `panel-title`, `panel-description`, `tag-size` and `tag-size-<choice>` in lowercase.
Use `tag-heading-` for headings. Use `tag-filled-`, `tag-outline-`, `tag-rounded-`, `tag-square-` and `tag-color-` for complete tag boxes.
The tests require unique names, roles and visible bounds. Missing product targets leave verification open.
Record mode, size, expected result, observed result and capture for each case.

For the measured Medium widths and row spacing, use the reference font and scale.
Allow one logical pixel for rounding. Compare the first row widths with 43, 83, 64, 70, 69, 44 and 66 pixels.
The first tag in each successive section starts 127 pixels below the previous section's first tag.
