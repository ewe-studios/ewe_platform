# Resizable source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/resizable.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#resizable).

The gallery registers [ResizableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L123). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L64).

## Questions and answers (Q&A)

- **What should the example show?** The left pane returns to 200 pixels.
- **What else should the check observe?** Check that resizing the left pane preserves all three pane names.
- **What is the record status?** These source observations support proposed checks.

## Reference images

The light capture shows Nested Panels and Growing Panel only.

- [Light Kit capture](../../../design/explorer-review/reference/light/57-resizable.jpg)

## Right pane minimum

The [button](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L251-L296) requests 80 pixels.
The right pane sets no explicit range. Its [default minimum](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/resizable/panel.rs#L266) is
[100 pixels](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/resizable/mod.rs#L14).
The [transfer calculation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/resizable/mod.rs#L492-L517) limits the amount a pane can give.
A 200-pixel pane can give only 100 under this rule. The agreed check still requires 80.
Confirm the actual Kit result and resolve the difference with the owner before changing the check.
