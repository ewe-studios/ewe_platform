# LayoutDirection source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/layout_direction.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/01-language.md#layoutdirection).

The gallery registers [LayoutDirectionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L106). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L75).

## Questions and answers (Q&A)

- **What should the example show?** The example places the Arabic form controls in right-to-left order.
- **What else should the check observe?** A direction change preserves a checked option.
- **What is the record status?** These source observations support proposed checks.

- [40-layout-direction](../../../design/explorer-review/reference/light/40-layout-direction.jpg)
- [LayoutDirection](../../../design/explorer-review/foundation/1320x1000-light/components/LayoutDirection.png)
