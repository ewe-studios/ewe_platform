---
id: desktop-cancel-binding
trigger: workbench
scope: Desktop dialog cancel action frame
---

# Check the desktop cancel action

Run the desktop frame tests from the repository root.

```sh
cargo test --locked --profile uat -p foundation_ui_native --features desktop --test desktop_language
```

The cancel case mounts the public CancelButton inside a modal.
The frame must keep the button name, tap reference, and action value.

[Findings](learnings.md)

[Results](progress.md)
