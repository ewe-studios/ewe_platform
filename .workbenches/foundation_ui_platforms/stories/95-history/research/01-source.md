# History source evidence

This example shares `EditorStory`. Kit has no dedicated `HistoryStory` registration. Inspect the editor surface in the reference example.
The Foundation outcome concerns the current entry and its remaining history. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L94)
- [crates/story/src/stories/editor_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs)
- [crates/base/src/history.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/history.rs)
- [crates/component/src/history.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/history.rs)
- [crates/base/src/undo_history.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/undo_history.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/08-messages.md#editor) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? Both changes return in their original order.
What does the image establish? It shows the Editor layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

Shared example in the Editor. No dedicated Kit capture exists for this story.
The Editor capture omits the Back and Forward controls for the proposed navigation case.

[Story](../STORY.md)
