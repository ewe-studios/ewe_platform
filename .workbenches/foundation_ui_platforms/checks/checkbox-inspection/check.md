---
id: checkbox-inspection
trigger: workbench
scope: native checkbox role and three-state observation
---

# Observe native checkbox state

Run the shared observer contract test from the assigned worktree.

```sh
cargo test --locked --profile uat -p foundation_ui \
  --features gpui-inspection --test gpui_inspection checkbox
```

Run the real Linux fixture in two isolated displays.

```sh
bash ci/run-desktop-linux.sh x11 cargo test --locked --profile uat \
  -p foundation_ui_native --features 'window-inspection-tests,hello-desktop-only' \
  --test inspection_spec
bash ci/run-desktop-linux.sh wayland cargo test --locked --profile uat \
  -p foundation_ui_native --features 'window-inspection-tests,hello-desktop-only' \
  --test inspection_spec
```

The fixture opens one named checkbox in a mixed state.
The observer reads mixed and sends one press. Read-only polling waits for checked.
A second press uses the same window. Read-only polling waits for unchecked.
Each transition uses one 45-second deadline with the fixture clock.
Each result must include the checkbox role, accessible name, and state.

Linux reads the Assistive Technology Service Provider Interface (AT-SPI) state set.
macOS reads the Accessibility value.
Windows reads the User Interface Automation (UIA) toggle state.

Run the live test on the configured Windows desktop.

```sh
cargo test --locked --profile uat -p foundation_ui_native \
  --features 'window-inspection-tests,hello-desktop-only' --test inspection_spec
```

Live verification on macOS and Windows remains pending.
The Linux process observer rejects typed text. [Issue #2341](https://github.com/ewe-studios/ewe_platform/issues/2341)
