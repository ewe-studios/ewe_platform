# Kbd gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/38-kbd.jpg)

Use the [measured comparison](visuals.md) for all three sections.
Run the [four gallery scenarios and nine focused checks](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/kbd/spec.rs) in both desktop fixtures.
Use English, light appearance and default text scale. Repeat at the reference width for absolute row geometry.
On Linux and Windows read Shift+Win+P, Ctrl+Win+T, Win+-, Win++, Esc, Backspace, / and Enter.
Repeat the first two and last in Outlined. Keep Label unchanged.
Record failures separately from missing measurements. A test listing does not verify a rendering.
