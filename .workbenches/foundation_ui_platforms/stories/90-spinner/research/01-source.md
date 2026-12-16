# Spinner source evidence

Kit registers `SpinnerStory` for this component. Compare all five sections with the [measured image](../checks/04-acceptance/visuals.md).
The Foundation outcome concerns the active task and its loading status. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L137)
- [crates/story/src/stories/spinner_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs)
- [crates/component/src/spinner.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/spinner.rs)

- [Sections and size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L397-L615)
- [Icon sizing](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/icon.rs#L265-L269)
- [Frame padding](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/group_box.rs#L145-L174)
- [Light theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json)
- [Palette](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json)
- `crates/assets/assets/icons/loader.svg`
- `crates/assets/assets/icons/loader-circle.svg`

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#spinner) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? Default has spokes. Both Icon rings share one shape and differ in color.
What does the image establish? It shows the Spinner layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/70-spinner.jpg)

[Story](../STORY.md)
