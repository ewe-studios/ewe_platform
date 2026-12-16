# Alert source evidence

Kit registers `AlertStory` for this component. Inspect Default, Variants, Banner and Custom icon.
Kit stores size and reporting visibility. Maintenance logs its action. Only reporting changes visibility.
The focused input and count belong to the Foundation base fixture.
See the [measured captures and source rules](../checks/04-acceptance/visuals.md).

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L69)
- [crates/story/src/stories/alert_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs)
- [crates/component/src/alert.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/alert.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#alert) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? The reporting banner disappears and the desktop update notice remains.
What does the image establish? It shows the Alert layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/03-alert.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/03-alert-page2.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/03-alert.jpg)

[Story](../STORY.md)
