# EditorDiff source

The Kit registers [EditorDiffStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L93) for EditorDiff.

The reference composes two Editor controls. The comparison behavior has a story-level source entry.

- [Explorer coverage](../../../checks/explorer-coverage/08-messages.md#editordiff)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/editor.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

## Reading the comparison

The [original document](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_preview.rs) has 64 lines.
The story changes four lines. It sets both editors to read-only and synchronizes only their vertical offsets.
The [gutter order](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/input/base/state.rs#L16065) starts at the text and moves outward.
Thus a left gutter with the icons option checked shows the number before the symbol when read from left to right.
The [toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) aligns Options right.
See the [measured sections](../checks/04-acceptance/visuals.md).
