# Source evidence for Settings

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#settings)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/setting/settings.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L523)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The story provides a reveal action for Auto Update and a separate action that sets the search query.

## Registration

The Kit gallery registers [SettingsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L128) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/62-settings.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/62-settings-page2.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/62-settings.jpg)

The [reveal contract](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/setting/settings.rs#L625-L639) keeps focus in place.
It clears a filter that hides the row. Assistive technology announces the item.
The first input inside Settings or ten active seconds starts the fade.
The [filter](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/setting/item.rs#L232-L250) includes descriptions.
Thus update matches Enable Notifications too. The custom repository row has no matching keyword.
