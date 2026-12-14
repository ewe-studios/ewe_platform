---
id: desktop-otp-popup-viewport
trigger: workbench
scope: Desktop verification codes, popup anchor geometry, and retained viewport rows
---

# Check desktop verification codes, popups, and viewport rows

Run the desktop action and simulated window tests.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language
```

The simulated platform sends input through the desktop host. It also measures the layout.
The verification field must keep partial digits local and submit the completed code once.
The popup must attach to its named trigger and stay within the viewport.
The conversation must retain the position of its current named row after a prepend.

[Results](progress.md) · [Findings](learnings.md)

Scroll the virtual collection through the simulated native pointer.
Check that each viewport update loads the named range and keeps the selection.
Check the requested row count and the disabled state.

Send desktop field, dialog, collection, and popup actions through the server dispatcher.
Check accepted field text, canceled dialog focus, row replacement, and popup placement.

Run the wire writer gate tests.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_wire --test integration writer_gate_tests
```

Vocabulary 18 exposes the viewport action to a native desktop reader.
The writer removes this action for earlier readers and other mount surfaces.
