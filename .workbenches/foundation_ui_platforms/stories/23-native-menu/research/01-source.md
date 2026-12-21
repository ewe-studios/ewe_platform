# Source evidence for Native Menu

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#nativemenu)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/native_menu/mod.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L130)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The Open Menu trigger delegates presentation to a supported host. The example receives the selected menu action.

## Registration

The Kit gallery registers [NativeMenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L113) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/47-nativemenu.jpg)

## Command handling

The builder and button call the same demo definition. Word Wrap starts true and changes only on its own action.
Github requests https://github.com. Search (SVG bytes) sends Search. Other enabled commands send their labels.
The Edit definition contains Copy, Paste, a separator and Share. Share offers Email and Message.
The story displays no action report.
The [fallback](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/native_menu/fallback.rs) constrains the popup to the window.
See [image measurements and live checks](../checks/04-acceptance/visuals.md).
