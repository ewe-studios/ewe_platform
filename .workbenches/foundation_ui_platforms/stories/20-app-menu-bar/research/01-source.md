# Source evidence for App Menu Bar

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#menu)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/menu/app_menu_bar.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/app_menus.rs#L10)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The Kit application creates its menu bar from application and Edit menus. File and Edit are test values for keyboard navigation.

## Registration

The gallery application uses the shared menu bar in the [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/app_menus.rs#L10). The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel is a related menu example. AppMenuBar has no dedicated Kit panel.

## Reference images

Shared example in the gallery shell. No dedicated Kit capture exists for this story.
The available captures omit the application menu bar and the open Edit menu.
