# Collapsible source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/collapsible.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#collapsible).

The gallery registers [CollapsibleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L82). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L585).

## Questions and answers (Q&A)

- **What should the example show?** Its options become visible below the trigger.
- **What else should the check observe?** Closing the group hides its options and preserves their values.
- **What is the record status?** These source observations support proposed checks.

- [16-collapsible](../../../design/explorer-review/reference/light/16-collapsible.jpg)
- [Collapsible](../../../design/explorer-review/foundation/1320x1000-light/components/Collapsible.png)
