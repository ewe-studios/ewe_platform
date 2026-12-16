# NativeMenu gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

Use the [measured visual guide](visuals.md) for each section.
Run the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/native_menu/desktop.rs`) in Local and signed Server modes.
The ten scenarios follow registration order. Two additional tests check Github and Disabled item.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_native_menu.rs`) reads named controls on the simulated desktop.
Record the native checks separately. Product verification remains pending.
