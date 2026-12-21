# RevealTabFocus source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/reveal_tab_focus.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#revealtabfocus).

The gallery registers [RevealTabFocusStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L124). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L65).

## Questions and answers (Q&A)

- **What should the example show?** Field 9 receives focus and appears in the inner viewport.
- **What else should the check observe?** Check that scrolling to reveal a field preserves its value.
- **What is the record status?** These source observations support proposed checks.

## Reference images

The light capture shows the initial position only. See the [measured layout](../checks/04-acceptance/visuals.md).

- [Light Kit capture](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)
