---
id: checkbox-desktop
trigger: workbench
scope: native desktop checkbox frame and change action
---

# Check the desktop Checkbox frame

Run from the assigned worktree. Use its Cargo storage and the pinned Rust tools.

```sh
cargo test --locked --profile uat -p foundation_ui_native --features desktop --test integration
```

The frame contains a named Checkbox with a mixed state and a locked Checkbox with a checked state.
The desktop host must load both controls and offer a change only for the mixed Checkbox.
That change must request the checked state.

The check starts no window. See the [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) for the live workflow.
