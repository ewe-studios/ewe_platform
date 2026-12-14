---
id: desktop-editor-input
trigger: workbench
scope: Named editor history and paired revision navigation
---

# Check desktop editor input

Run the simulated desktop editor tests.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language editor_input
```

Select the whole document, replace it, and save.
Undo and redo across the named save replies.
Move the caret before the final Unicode character and insert text.
Check that each saved draft keeps valid text.

Move between paired revision lines with the named previous and next controls.
Check both panes after each action and check that the final next control is disabled.

[Results](progress.md) · [Findings](learnings.md)
