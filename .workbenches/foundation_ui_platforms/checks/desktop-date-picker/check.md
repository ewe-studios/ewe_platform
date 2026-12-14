---
id: desktop-date-picker
trigger: workbench
scope: Named date range editor and keyboard focus
---

# Check the desktop date picker

Run the desktop language test for the controlled date editor.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language date_picker
```

Focus the named date trigger. Press Enter and check its expanded state.
Press Escape twice. Check that one cancel action returns focus to the trigger.
Open the editor again. Check that a disabled date cannot take focus.
Choose the start and end with Enter. Check that the initial draft cannot commit.
Confirm the complete range and verify the value and focus.

[Results](progress.md) · [Findings](learnings.md)
