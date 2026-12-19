# Icon gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/34-icon.jpg)

## After the gallery feature

Use the [measured visual checklist](visuals.md). Start each scenario with a fresh English light desktop at 1141 × 1399.
Run the 16 scenarios and four outline rows in Local and signed Server modes.
From the checkout root, after registration, run the following command.

```sh
cargo test --manifest-path backends/foundation_ui/examples/component_explorer/Cargo.toml --features desktop-headless-acceptance --test desktop_headless -- icon::
```

Require 20 passing cases per mode and exit code zero. Reject a missing case or a skipped mode.
Record the case, mode, observed value and capture. A mismatch leaves the check open.
The specification (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/icon/spec.rs`)
uses the desktop driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_icon.rs`).
The proposed targets identify the six frames and drawing marks. Map them to the product when available.
Check the remaining image details in the visual checklist before reporting a match.
