---
id: desktop-calendar-colors
trigger: workbench
scope: Calendar range keys and independent color channel input
---

# Check calendar and color input on desktop

Run the simulated calendar and color keyboard checks.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language calendar_colors
```

Move a week down and up in the calendar. Use Right to pass a disabled date.
Select two days across a month boundary and verify the accepted range.
Check that navigation alone sends no selection.

Step each named color channel. Verify the corresponding hexadecimal value and the unchanged channels.
Each step must reach the named picker action once.

[Results](progress.md) · [Findings](learnings.md)
