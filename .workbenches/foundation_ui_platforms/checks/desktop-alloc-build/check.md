# Allocation-only component build check

Run from the workspace with the assigned Cargo storage.

```sh
cargo check --locked --offline --profile uat -p foundation_ui --no-default-features --features components
cargo test --locked --offline --profile uat -p foundation_ui_native --no-fail-fast -- --nocapture
cargo test --locked --offline --profile uat -p foundation_ui_native --no-fail-fast --features app -- --nocapture
cargo test --locked --offline --profile uat -p foundation_ui_native --no-fail-fast --features tasks -- --nocapture
cargo test --locked --offline --profile uat -p foundation_ui_native --no-fail-fast --features android-device-host,tasks -- --nocapture
```

Use the existing package-scoped Windows workflow to repeat the package result on Windows.
