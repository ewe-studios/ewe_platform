# Input gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/36-input-visual-only.jpg)
- [View 2](../../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg)
- [View 3](../../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg)

Use the [measured section guide](visuals.md) for the three light captures.
Run every case in Local and signed Server modes. Record each result separately.
Check both typing and pasting in the suffix field. Validation accepts floating-point numbers.

### Enter an unlisted value

The existing `SUGGESTION_KEYS` setup enters `xz` and advances the test clock by 150 milliseconds.
Check the unchanged draft and empty results before Enter.
The case `enter_submits_unrestricted_list_text` presses Enter once.
Verify the submitted value and the field both read `xz`. No suggestion row appears.
