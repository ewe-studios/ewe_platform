# GroupBox source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/group_box.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#groupbox).

The gallery registers [GroupBoxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L98). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L67).

## Questions and answers (Q&A)

- **What should the example show?** Only Product updates changes. Both adjacent checkboxes keep their values.
- **What else should the check observe?** The Without Title example keeps its content and omits title space.
- **What is the record status?** These source observations support proposed checks.

## Reference images

The [section measurements](../checks/04-acceptance/visuals.md) describe the light capture. The last frame extends below the image.

- [Light Kit capture](../../../design/explorer-review/reference/light/32-groupbox.jpg)
