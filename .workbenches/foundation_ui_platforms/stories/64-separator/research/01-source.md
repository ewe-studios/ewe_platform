# Separator source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/separator.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#separator).

The gallery registers [SeparatorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L127). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L42).

## Questions and answers (Q&A)

- **What should the example show?** Horizontal lines span across content and vertical lines divide adjacent items.
- **What else should the check observe?** The label remains between the two horizontal line segments.
- **What is the record status?** These source observations support proposed checks.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/61-separator.jpg)

## Gallery distinctions

The [story source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs) shows four vertical rules without action controls.
In Context uses plain text for Docs, GitHub and Source. Two dashed vertical separators divide these values.
The [visual checks](../checks/04-acceptance/visuals.md) distinguish measured bounds from source dimensions.
