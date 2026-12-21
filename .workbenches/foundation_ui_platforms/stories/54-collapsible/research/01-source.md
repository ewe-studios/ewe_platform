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

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/16-collapsible.jpg)

The light image ends after Row actions. [Visual evidence](../checks/04-acceptance/visuals.md) separates image measurements from source rules.
The [avatar initials test](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/avatar/avatar.rs#L301) maps Jason Lee to JL.
