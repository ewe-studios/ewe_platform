# Combobox gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/18-combobox.jpg)
- [View 2](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

[Measured layout and manual checks](visuals.md)

Register `acceptance/controls/combobox/mod.rs` in the simulated desktop suite.
Run all 29 cases in Local and in-process Server modes. Compare the rendered results against both images.
Record each mismatch by section and mode. Keep the result pending until all 58 runs and visual checks pass.

The desktop fixture uses a local service. Record external signed Server results separately. These 58 runs cannot verify that connection.
