# GridLayout source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/grid_layout.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#gridlayout).

The gallery registers [GridLayoutStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L97). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L304).

## Questions and answers (Q&A)

- **What should the example show?** The original card bounds return.
- **What else should the check observe?** Turning Editable off prevents the same drag from moving the card.
- **What is the record status?** These source observations support proposed checks.

- [31-gridlayout](../../../design/explorer-review/reference/light/31-gridlayout.jpg)
- [GridLayout](../../../design/explorer-review/foundation/1320x1000-light/components/GridLayout.png)
