# Source evidence for Context Menu

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#menu)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/menu/context_menu.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L311)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The Menu panel attaches context actions to named sample areas.

## Registration

The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel contains the shared ContextMenu example. ContextMenu has no dedicated Kit panel.

## Reference images

Shared example in the Menu. No dedicated Kit capture exists for this story.
The Menu panel shows the right-click targets.

- [Light Kit capture](../../../design/explorer-review/reference/light/43-menu.jpg)
