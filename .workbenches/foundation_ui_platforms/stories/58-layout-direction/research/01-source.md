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

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/40-layout-direction.jpg)

## State and actions

The [initial values](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L52-L66) include the Arabic greeting. Clear it before testing entry.
The global setting changes the application direction. A local row reversal alone cannot prove this.
Only the direction button, tabs, inputs, switch, slider and checkbox change state.
The three bottom buttons have no action handlers. The source supplies no save message or reset command.
The [measurements](../checks/04-acceptance/visuals.md) distinguish the initial image from later interactions.
