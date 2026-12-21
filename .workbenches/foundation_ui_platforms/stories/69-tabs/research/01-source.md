# Tabs source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tab/mod.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#tabs).

The gallery registers [TabsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L142). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L154).

## Questions and answers (Q&A)

- **What should the example show?** The selected indicator moves to Documents.
- **What else should the check observe?** Add a tab in Dynamic Tabs and confirm existing tabs keep their order.
- **What is the record status?** These source observations support proposed checks.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/75-tabs.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/75-tabs-page2.jpg)

## Additional evidence

[Story state and commands](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L52-L145)
show that drag follows the selected identity. Close retains the position and clamps it to the remaining range.
[Menu construction](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tab/tab_bar.rs#L934-L969)
puts the caret before the suffix and includes disabled choices.
See the [capture measurements](../checks/04-acceptance/visuals.md).
