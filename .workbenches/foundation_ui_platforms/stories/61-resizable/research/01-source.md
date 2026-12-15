# Resizable source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/resizable.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#resizable).

The gallery registers [ResizableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L123). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L64).

## Questions and answers (Q&A)

- **What should the example show?** The left pane returns to 200 pixels.
- **What else should the check observe?** Check that resizing the left pane preserves both pane names.
- **What is the record status?** These source observations support proposed checks.

- [57-resizable](../../../design/explorer-review/reference/light/57-resizable.jpg)
- [Resizable](../../../design/explorer-review/foundation/1320x1000-light/components/Resizable.png)
