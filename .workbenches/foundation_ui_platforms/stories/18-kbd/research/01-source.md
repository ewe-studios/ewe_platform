# Source evidence for Kbd

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#kbd)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/kbd.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L45)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The Kit panel shows default key combinations, outlined hints and custom hint text. It binds no commands.

## Registration

The Kit gallery registers [KbdStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L104) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/38-kbd.jpg)


[Measured layout and source dimensions](../checks/04-acceptance/visuals.md) distinguish the inner row from its outer frame.
The formatter uses Command symbols on Mac and Win with plus separators on other desktop hosts.
The story supplies literal labels separately. Escape and the literal Esc differ on Mac.
