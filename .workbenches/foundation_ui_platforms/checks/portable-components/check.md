---
id: portable-components
trigger: workbench
scope: shared component rules and the existing browser component contract
---

# Check portable component rules

Run from the assigned worktree. Use the Cargo storage for that worktree.

```sh
cargo fmt -p foundation_ui -p foundation_ui_components -- --check
cargo clippy --locked -p foundation_ui --all-targets -- -D warnings
cargo clippy --locked -p foundation_ui --features web --all-targets -- -D warnings
cargo test --locked -p foundation_ui
cargo test --locked -p foundation_ui --features web
cargo test --locked -p foundation_ui_components
cargo tree --locked -p foundation_ui --edges normal
cargo check --locked -p foundation_ui --target wasm32-unknown-unknown
cargo check --locked -p foundation_ui --features web --target wasm32-unknown-unknown
cargo check --locked -p foundation_ui_components --target wasm32-unknown-unknown
cargo check --locked -p foundation_auth_ui --all-features
cargo check --locked -p foundation_ui_native --no-default-features
node --test backends/foundation_wasm_ui/integration/test/*.test.js backends/foundation_ui/integration/test/*.test.js
python3 scripts/ci/tests/test_ui_behaviours.py
python3 scripts/ui/check_behaviours.py ios
python3 scripts/ui/check_behaviours.py android
```

Expect the shared test target to pass all four cases. The cases cover checkbox, toggle group, and range rules.
The component test invokes a checkbox change callback and checks the submitted field name and value.
The compatibility example uses the existing package root and module paths.
The dependency tree for the default build must contain only `foundation_ui`.
The browser suite must report no failures. Its legacy document fixture case can skip when the fixture is absent.

The WebAssembly (Wasm) check compiles the component package for the browser. It does not drive browser input.
Use the [release conditions](../../RELEASE.md) for host observations.
