---
id: desktop-native-lint
trigger: workbench
scope: Native renderer and its acceptance targets
---

# Check native desktop lint and behavior

Use the assigned fixture or worktree and its configured Cargo storage.

On Linux, run the strict Clippy command from the hosted failure.

```sh
cargo clippy --locked --offline --profile uat -p foundation_ui_native \
  --all-features --all-targets --no-deps -- -D warnings
```

On macOS, run the simulated desktop tests.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language \
  --test desktop_visual_components --test integration --no-fail-fast
```

The tests use the simulated window platform.

See [the hosted job](https://github.com/ewe-studios/ewe_platform/actions/runs/49377613660/job/151971929986) and [the desktop lint issue](https://github.com/ewe-studios/ewe_platform/issues/2192).
