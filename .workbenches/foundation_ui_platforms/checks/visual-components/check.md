---
id: visual-components
trigger: workbench
scope: Public Picture and Carousel controls
---

# Check the visual components

Run these commands from the assigned worktree with its configured Cargo storage.

```sh
cargo fmt -p foundation_ui -- --check
cargo clippy --locked -p foundation_ui --features components --all-targets -- -D warnings
cargo test --locked -p foundation_ui --features components
cargo check --locked -p foundation_ui --features components --target wasm32-unknown-unknown
```

Picture keeps its description when the source is missing. A source can use caller style classes.
Carousel keeps the active item at a bounded edge. It wraps when the caller enables looping.
The public view shows the available navigation controls and the selected page.
The vertical layout shows several items from the active position in order.
The page control keeps its named action, stable value, and signed state request.

Run the desktop contract through the native decoder and action registry.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_visual_components
```

The desktop check uses the GPUI simulated platform for input and viewport measurements.
It checks named controls and actual action replies without a visible window.

Run the shared plot and DrawingSurface wire checks.

```sh
cargo test --locked --offline --profile uat -p foundation_ui --features components --test ui_base plot
cargo test --locked --offline --profile uat -p foundation_ui_wire --test integration
```

The chart check measures marks after native paint. It compares each mark with its named values.
The wire check rejects invalid coordinates and frames that exceed the configured size.

See the [Visual information feature](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/features/01-outcome.md).

[Results](progress.md) · [Findings](learnings.md)
