# Dock source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/dock/dock.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#dock).

The gallery registers [DockStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L91). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L217).

## Questions and answers (Q&A)

- **What should the example show?** Preview returns to its saved position.
- **What else should the check observe?** Lock the layout before attempting to move a pane.
- **What is the record status?** These source observations support proposed checks.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/25-dock.jpg)
