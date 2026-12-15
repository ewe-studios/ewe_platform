# VirtualList source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/virtual_list.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/05-collections.md#virtuallist).

The gallery registers [VirtualListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L151). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L200).

## Questions and answers (Q&A)

- **What should the example show?** Row 25 appears centered vertically.
- **What else should the check observe?** For Short, verify that a fitting axis has no scroll distance.
- **What is the record status?** These source observations support proposed checks.

- [84-virtuallist](../../../design/explorer-review/reference/light/84-virtuallist.jpg)
- [VirtualList](../../../design/explorer-review/foundation/1320x1000-light/components/VirtualList.png)
