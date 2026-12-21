# Editor source

The Kit registers [EditorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L94) for Editor.

The base reference defines behavior before the themed component presents it.

- [Explorer coverage](../../../checks/explorer-coverage/08-messages.md#editor)
- [Base reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/input/base/undo_manager.rs)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/editor.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/28-editor.jpg)

## Evidence limits

[Code document](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_preview.rs) supplies all 64 lines.
The [Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L139-L514) supplies the initial documents, decoration ranges, toolbar layout, choices and completion provider.
The light capture ends at line 56. It shows neither an open menu nor the other two documents.
Use the [visual comparison](../checks/04-acceptance/visuals.md) to distinguish measured positions from source settings.
