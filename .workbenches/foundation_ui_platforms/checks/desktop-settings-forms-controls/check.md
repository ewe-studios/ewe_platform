---
id: desktop-settings-forms-controls
trigger: workbench
scope: Settings and Forms component contracts in the headless desktop host
---

# Check desktop Settings and Forms controls

Use the assigned worktree and the configured Cargo storage.
Run every Settings and Forms reference contract in the desktop integration test.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test integration desktop_settings_forms_tests -- --include-ignored
```

A control must mount with its named identity and desktop node kind.
Interactive checks verify the value and action through the native core.
A missing native kind fails the contract for that control.
The GPUI test platform dispatches keyboard, pointer, and accessibility actions without opening a desktop window.
Live assistive technology and microphone input require separate checks.

See the [Settings catalog](../../stories/02-choose/catalog.md) and the [Forms catalog](../../stories/03-enter/catalog.md).
