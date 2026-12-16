# Progress source evidence

Kit registers `ProgressStory` for this component. Inspect Upload and Circular in the reference example.
The Foundation outcome concerns the upload and its reported value. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L119)
- [crates/story/src/stories/progress_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs)
- [crates/base/src/progress.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/progress.rs)
- [crates/component/src/progress/mod.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/progress/mod.rs)
- [crates/base/examples/showcase/components/progress.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/progress.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#progress) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? Play advances both displays every 15 milliseconds. The story has no cancellation action.
What does the image establish? It shows the Progress layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/53-progress.jpg)

[Story](../STORY.md)
