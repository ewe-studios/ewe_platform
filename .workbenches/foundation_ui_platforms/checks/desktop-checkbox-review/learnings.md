# Desktop Checkbox findings

## 15 December 2026

The [setting story](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/STORY.md) requires a locked setting to keep its value.
The [navigation plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#acceptance-examples) also requires independent state after a Settings visit.
The [nine checks](progress.md#results) verify the desktop behavior for [issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435).

## Reference choices

The [pinned story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L77-L220) starts with Remember this device selected.
Product updates, the box without visible text and the three label examples start clear.
The box without visible text has the accessible name “Select item”.

The [file list](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L114-L149) starts with only `README.md` selected.
The Explorer uses “All project files” for that group. It keeps “All files” for Notes and Photos.
This distinction lets the user change `Cargo.toml` and `main.rs` without changing the preview.

The [reference toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) offers four sizes.
The Explorer uses four buttons and keeps the existing 20-pixel Medium indicator.
The other sizes use adjacent desktop scale steps. The test measures the control without text at the default scale.
It does not compare reference pixels or check the appearance of every row.

## Disabled state

AccessKit is the library that supplies accessibility nodes to the platform.
The desktop rendering library at revision `fea8ce2` writes the disabled flag to the node.
Its diagnostic tree includes the toggle value but omits the disabled flag.
The first check incorrectly treated this omission as an enabled control.

The [desktop renderer](../../../../backends/foundation_ui_native/src/desktop/host.rs#L3209) calls `gpui::Element::write_a11y_info` on the rendered control during simulated tests.
The [test host](../../../../backends/foundation_ui_native/src/desktop/host/headless.rs#L202) reads the resulting AccessKit disabled flag.
The diagnostic tree still supplies the role, name and toggle state. On macOS a numeric value of two indicates mixed selection.
The test checks accepted changes and focus refusal. It does not count transport messages or listen to a screen reader.

## Terms link

The [reference help](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L217) includes a separate link.
The first implementation supplied only text. The link test found zero matching roles before any click.
The [desktop decoder](../../../../backends/foundation_ui_native/src/desktop/view.rs#L603) rejects mobile commands, including the mobile browser command.

The [launcher](../../../../backends/foundation_ui/examples/component_explorer/src/desktop_assets.rs#L32) registers the destination for one control name and key.
The [host](../../../../backends/foundation_ui_native/src/desktop/host.rs#L808) checks the enabled control, action and key. It requests the registered address only after a successful update.
The [simulated host](../../../../backends/foundation_ui_native/src/desktop/host/headless.rs#L184) records requests in memory. Each read clears the recorded requests.
A single request proves that the host asks to open the address once.
The recorder does not open a browser, reach the destination or prove that a browser displays the page.
