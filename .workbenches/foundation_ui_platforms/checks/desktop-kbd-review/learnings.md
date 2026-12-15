# Desktop keyboard hint findings

A chord combines a key with modifiers such as Shift or Command.
The [pinned panel](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L44-L99) displays hints without running commands.

| Group | What the reader sees |
| --- | --- |
| Default | Command with Shift and P, Command with Control and T, minus and plus with Command, Escape, Backspace, slash and Enter |
| Outlined | The same two letter chords and Enter with borders |
| Label | Esc, ⌘1–9, ↑↓ and an outlined Enter / Tab |

The panel centers the groups and wraps the hints. It has no action toolbar or command handler.
The [component formatter](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/kbd.rs#L144-L225) selects modifier names and key symbols for the host.
Literal labels retain their exact characters on every host.

The [current sample](../../../../backends/foundation_ui/examples/component_explorer/src/panels/settings_samples.rs) supplies three parsed hints.
Its shared class gives every hint the same border.
The [keyboard component](../../../../backends/foundation_ui/src/gpui/kbd.rs) only accepts parsed bindings.
The missing examples require separate support for literal labels and outlines.

Each scenario requests only the hints it reads.
A missing outlined hint must not prevent the desktop observer from reading plus, minus or Escape.
The expected strings come from the reference and host conventions. The tests do not call the production formatter.
