---
id: portable-components
trigger: workbench
scope: shared component rules and the existing browser component contract
---

# Check portable component rules

Run from the assigned worktree. Use the Cargo storage for that worktree.

```sh
cargo fmt -p foundation_ui_components -- --check
cargo clippy --locked -p foundation_ui_components --all-targets -- -D warnings
cargo test --locked -p foundation_ui_components
cargo check --locked -p foundation_ui_components --target wasm32-unknown-unknown
node --test backends/foundation_wasm_ui/integration/test/*.test.js backends/foundation_ui_components/integration/test/*.test.js
```

Expect the shared test target to pass all four cases. The cases cover checkbox, toggle group, and range rules.
The component test invokes a checkbox change callback and checks the submitted field name and value.
The browser suite must report no failures. Its legacy document fixture case can skip when the fixture is absent.

The WebAssembly (Wasm) check compiles the component package for the browser. It does not drive browser input.
Use the [release conditions](../../RELEASE.md) for host observations.
