# Scrollbar source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/scrollbar.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/05-collections.md#scrollbar).

The gallery registers [ScrollbarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L125). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L110).

## Questions and answers (Q&A)

- **What should the example show?** The vertical track moves left and the horizontal track moves to the top.
- **What else should the check observe?** Switch to Short and check that any fitting axis has no draggable thumb.
- **What is the record status?** These source observations support proposed checks.

## Reference images

The light capture shows the initial list. See [measurements and missing states](../checks/04-acceptance/visuals.md).

- [Light Kit capture](../../../design/explorer-review/reference/light/59-scrollbar.jpg)
