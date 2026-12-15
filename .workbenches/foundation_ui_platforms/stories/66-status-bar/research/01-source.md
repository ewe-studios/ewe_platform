# StatusBar source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/status_bar.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#statusbar).

The gallery registers [StatusBarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L138). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L58).

## Questions and answers (Q&A)

- **What should the example show?** The editor values remain readable and the alignment example keeps distinct regions.
- **What else should the check observe?** Static status text does not dispatch an action.
- **What is the record status?** These source observations support proposed checks.

- [71-statusbar](../../../design/explorer-review/reference/light/71-statusbar.jpg)
- [StatusBar](../../../design/explorer-review/foundation/1320x1000-light/components/StatusBar.png)
