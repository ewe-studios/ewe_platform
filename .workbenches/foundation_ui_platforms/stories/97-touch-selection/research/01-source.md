# TouchSelection source evidence

This example shares `InputStory`. Kit has no dedicated `TouchSelectionStory` registration. Inspect the default input in the reference example.
The Foundation outcome concerns the selected range and its visible handles. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L102)
- [crates/story/src/stories/input_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs)
- [crates/base/src/touch_selection.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/touch_selection.rs)
- [crates/component/src/touch_selection/mod.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/touch_selection/mod.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/03-forms.md#input) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

[light 36-input-visual-only-page2](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg) · [light 36-input-visual-only-page3](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg) · [light 36-input-visual-only](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)

## Questions and answers (Q&A)

What should the reviewer observe? The clipboard receives the final two words once.
What does the image establish? It shows the Input layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

[Story](../STORY.md)
