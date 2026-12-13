---
id: gpui-inspection
trigger: workbench
scope: desktop inspection exports, fixture access and dependency selection
---

# Check desktop inspection ownership

Run the compile and capture fixture checks from the assigned worktree.
Use the Cargo storage for that worktree.

```sh
cargo fmt -p foundation_ui -p foundation_ui_native -- --check
cargo clippy --locked -p foundation_ui --features gpui-inspection --all-targets -- -D warnings
cargo test --locked -p foundation_ui --features gpui-inspection --test gpui_inspection
cargo test --locked -p foundation_ui_native --features window-inspection-tests,hello-desktop-only --test inspection_spec --no-run
cargo tree --locked -p foundation_ui --edges normal
cargo tree --locked -p foundation_ui --target wasm32-unknown-unknown --features web --edges normal
cargo tree --locked -p foundation_ui_native --target aarch64-apple-ios --edges normal
cargo tree --locked -p foundation_ui_native --target aarch64-linux-android --edges normal
```

The saved capture test reads the first and last pixels and rejects a position outside the capture.
The native test executable must link against the new inspection exports.
The default `foundation_ui` tree contains only `foundation_ui`. The browser and mobile trees exclude the desktop inspection dependencies.

Run the native test executable in the isolated sessions defined by the [native test guide](../../../../backends/foundation_ui_native/docs/usage/testing.md).
Use Dark Tower for Linux X11, Linux Wayland and Windows. Use an isolated session for macOS.
Record the platform, command, result and captures. Keep compile evidence distinct from a live window observation.
