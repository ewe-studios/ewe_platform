---
id: checkbox-browser
trigger: workbench
scope: browser rendering, action values, mixed state, and disabled checkbox behavior
---

# Check the shared Checkbox in a browser

Run the shared component tests from the repository root.

```sh
CARGO_BUILD_JOBS=1 cargo test --locked -p foundation_ui --features components --test ui_base checkbox
CARGO_BUILD_JOBS=1 cargo test --locked -p foundation_ui --features components --test ui_base button
```

Run the JavaScript frame tests from the repository root.

```sh
node --test backends/foundation_wasm_ui/integration/test/actions-manager.test.js \
  backends/foundation_wasm_ui/integration/test/frames-apply.test.js
```

The frame test checks a native checkbox input, its accessible label, its checked value, its mixed state, and its disabled state.
The action test checks true and false values and rejects a disabled change.

For Chromium, follow the local browser build steps in the [Component Explorer guide](../../../../backends/foundation_ui/examples/component_explorer/README.md#run-the-generated-local-browser-host).
Run the Checkbox navigation and state check after the Explorer catalog registers it.

```sh
CARGO_BUILD_JOBS=1 cargo test --locked -p component_explorer --test acceptance catalog:: \
  -- --ignored --test-threads=1
```

The browser check selects Notes and expects All files to expose a mixed state.
It activates All files and expects both files selected once.
It checks that the disabled file does not change.
It opens Product updates, returns to Checkbox, and checks that its independent state remains.

The browser uses the native checkbox indeterminate property for its mixed accessibility state.
Read the browser accessibility state when the driver exposes it.
Read the native `indeterminate` property as a separate result.

Use the assigned worktree Cargo storage. Record the browser, delivery mode, command, result, and capture path in [progress](progress.md).
