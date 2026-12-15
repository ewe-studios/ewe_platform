# Popup source evidence

This example shares `PopoverStory`. Kit has no dedicated `PopupStory` registration. Inspect Boundary in the reference example.
The Foundation outcome concerns the anchor and the available window area. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L118)
- [crates/story/src/stories/popover_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs)
- [crates/base/src/popup.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/popup.rs)
- [crates/component/src/popover.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/popover.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#popover) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? The panel adjusts its position and its commands remain reachable.
What does the image establish? It shows the Popover layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

Shared example in the Popover. No dedicated Kit capture exists for this story.
The Boundary section shows the popup triggers in separate panes.

- [Light Kit capture](../../../design/explorer-review/reference/light/52-popover.jpg)

[Story](../STORY.md)
