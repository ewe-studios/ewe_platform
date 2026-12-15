# Source evidence for Command

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#command)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/command/command.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L603)
- The Kit component source supplies the behavior reference.

## Behavior evidence

Calculator is disabled in Suggestions. The confirmation callback provides the example result.

## Registration

The Kit gallery registers [CommandStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L85) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/19-command.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/19-command-page2.jpg)
